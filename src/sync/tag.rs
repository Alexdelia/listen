use std::{collections::HashSet, path::Path};

use id3::{Tag, TagLike as _, Version, frame::ExtendedText};
use miette::{IntoDiagnostic as _, WrapErr as _};
use musicbrainz_rs::entity::recording::Recording;

use crate::{
	alias,
	library::tag::{ARTIST, ARTIST_SORT, TITLE_SORT},
	romaji,
};

const RECORDING_MBID: &str = "MusicBrainz Track Id";
const SUBTITLE: &str = "TIT3";
const GENRE: &str = "TCON";

pub(super) fn write(path: &Path, recording: &Recording) -> miette::Result<()> {
	let mut tag = Tag::read_from_path(path).unwrap_or_default();

	if !recording.title.is_empty() {
		tag.set_title(recording.title.as_str());
	}

	let artist = artist(recording);
	if !artist.is_empty() {
		tag.set_text_values(ARTIST, artist);
	}

	match title_sort(recording) {
		Some(sort) => tag.set_text(TITLE_SORT, sort),
		None => drop(tag.remove(TITLE_SORT)),
	}

	match artist_sort(recording) {
		Some(sort) => tag.set_text_values(ARTIST_SORT, sort),
		None => drop(tag.remove(ARTIST_SORT)),
	}

	match subtitle(recording) {
		Some(subtitle) => tag.set_text(SUBTITLE, subtitle),
		None => drop(tag.remove(SUBTITLE)),
	}

	let genre = genre(recording);
	if genre.is_empty() {
		tag.remove_genre();
	} else {
		tag.set_text_values(GENRE, genre);
	}

	drop(tag.add_frame(ExtendedText {
		description: RECORDING_MBID.to_owned(),
		value: recording.id.clone(),
	}));

	tag.write_to_path(path, Version::default())
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to write metadata to {}", path.display()))
}

pub(super) fn title_sort(recording: &Recording) -> Option<String> {
	let title = recording.title.trim();

	if romaji::latin(title) {
		return None;
	}

	romaji::of(title).or_else(|| romaji::of(reading(recording)?))
}

fn reading(recording: &Recording) -> Option<&str> {
	let alias = recording.aliases.as_deref()?;
	let title = recording.title.trim();

	alias
		.iter()
		.find(|each| each.name.trim() == title && romaji::kana(each.sort_name.trim()))
		.or_else(|| {
			alias
				.iter()
				.find(|each| romaji::kana(each.sort_name.trim()))
		})
		.map(|each| each.sort_name.trim())
}

fn artist(recording: &Recording) -> Vec<&str> {
	recording
		.artist_credit
		.as_deref()
		.unwrap_or_default()
		.iter()
		.map(|credit| credit.artist.name.trim())
		.filter(|name| !name.is_empty())
		.collect()
}

pub(super) fn artist_sort(recording: &Recording) -> Option<Vec<String>> {
	let artist_credit = recording.artist_credit.as_ref()?;
	let mut moved = false;

	let sort = artist_credit
		.iter()
		.map(|credit| {
			let name = credit.artist.name.trim();

			if romaji::latin(name) {
				return name.to_owned();
			}

			let sort_name = credit.artist.sort_name.trim();

			if !sort_name.is_empty() && romaji::latin(sort_name) {
				moved = true;
				return sort_name.to_owned();
			}

			romaji::of(name).map_or_else(
				|| name.to_owned(),
				|romaji| {
					moved = true;
					romaji
				},
			)
		})
		.collect::<Vec<_>>();

	moved.then_some(sort)
}

pub(super) fn subtitle(recording: &Recording) -> Option<String> {
	let other_name = alias::other_name(recording.aliases.as_deref(), &recording.title);
	let comment = recording
		.disambiguation
		.as_deref()
		.map(str::trim)
		.filter(|comment| !comment.is_empty());

	match (other_name, comment) {
		(Some(name), Some(said)) => Some(format!("{name} ({said})")),
		(Some(name), None) => Some(name.to_owned()),
		(None, Some(said)) => Some(said.to_owned()),
		(None, None) => None,
	}
}

fn genre(recording: &Recording) -> Vec<&str> {
	let genre_list = recording
		.genres
		.iter()
		.flatten()
		.map(|genre| genre.name.as_str());
	let tag_list = recording.tags.iter().flatten().map(|tag| tag.name.as_str());

	let mut name_list = genre_list
		.chain(tag_list)
		.collect::<HashSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();
	name_list.sort_unstable();

	name_list
}
