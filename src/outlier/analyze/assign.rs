use std::collections::{HashMap, HashSet};

use crate::declaration::{Entry, Source};

use super::super::{
	fetch::{Listen, ListenCount},
	meta::Meta,
	song::Song,
};

pub(super) struct Assignment<'listen> {
	pub consumed: HashSet<&'listen Source>,
	pub per_entry: Vec<u32>,
}

struct Credit<'listen> {
	count: u32,
	entry: Vec<usize>,
	mbid: &'listen Source,
}

pub(super) fn assign<'listen>(
	list: &[Entry],
	listen: &'listen ListenCount,
	meta: &Meta,
) -> Assignment<'listen> {
	let song = songs(list, meta);
	let index = list
		.iter()
		.enumerate()
		.map(|(position, entry)| (&entry.source, position))
		.collect::<HashMap<_, _>>();
	let credit_list = listen
		.iter()
		.filter_map(|(mbid, listened)| {
			credited(&index, &song, mbid, listened).map(|entry| Credit {
				count: listened.count,
				entry,
				mbid,
			})
		})
		.collect::<Vec<_>>();

	Assignment {
		consumed: credit_list.iter().map(|credit| credit.mbid).collect(),
		per_entry: tally(list.len(), &credit_list),
	}
}

fn songs(list: &[Entry], meta: &Meta) -> Vec<Option<Song>> {
	list.iter()
		.map(|entry| {
			meta.get(&entry.source)
				.map(|title_artist| Song::new(&title_artist.0, &title_artist.1))
		})
		.collect()
}

fn credited(
	index: &HashMap<&Source, usize>,
	song: &[Option<Song>],
	mbid: &Source,
	listened: &Listen,
) -> Option<Vec<usize>> {
	if let Some(&position) = index.get(mbid) {
		return Some(vec![position]);
	}

	let heard = Song::new(&listened.track, &listened.artist);
	let matched = song
		.iter()
		.map(|each| {
			let declared = each.as_ref()?;

			declared.matches(&heard)
		})
		.collect::<Vec<_>>();

	let Some(best) = matched.iter().flatten().copied().max() else {
		return unique_title(song, &heard).map(|position| vec![position]);
	};

	Some(
		matched
			.iter()
			.enumerate()
			.filter_map(|(position, each)| (*each == Some(best)).then_some(position))
			.collect(),
	)
}

fn tally(len: usize, credit_list: &[Credit<'_>]) -> Vec<u32> {
	let mut total: HashMap<usize, u32> = HashMap::new();

	for credit in credit_list {
		for position in &credit.entry {
			let count = total.entry(*position).or_default();
			*count = count.saturating_add(credit.count);
		}
	}

	(0..len)
		.map(|position| total.get(&position).copied().unwrap_or_default())
		.collect()
}

fn unique_title(song: &[Option<Song>], heard: &Song) -> Option<usize> {
	unique(song, |declared| declared.same_title(heard))
		.or_else(|| unique(song, |declared| declared.same_stripped_title(heard)))
}

fn unique(song: &[Option<Song>], matches: impl Fn(&Song) -> bool) -> Option<usize> {
	let mut candidate = song
		.iter()
		.enumerate()
		.filter_map(|(position, each)| each.as_ref().is_some_and(&matches).then_some(position));
	let first = candidate.next()?;

	candidate.next().is_none().then_some(first)
}
