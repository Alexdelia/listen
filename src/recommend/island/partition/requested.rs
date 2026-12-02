use std::collections::BTreeSet;

use miette::miette;

use crate::declaration::Source;

use crate::format::genre_list::SEPARATOR;

use super::{super::seed::Library, Request};

pub(super) fn island(
	library: &Library,
	genre: &[Vec<String>],
	request: &Request,
) -> miette::Result<(String, Vec<usize>)> {
	let mut member = BTreeSet::new();

	for mbid in &request.recording {
		match library.seed.iter().position(|seed| seed.mbid == *mbid) {
			Some(index) => {
				member.insert(index);
			}
			None if library.declared.contains(mbid) => return Err(unsupported(*mbid)),
			None => return Err(undeclared(*mbid)),
		}
	}

	for token in &request.genre {
		let token = token.to_lowercase();
		let matched: Vec<usize> = genre
			.iter()
			.enumerate()
			.filter(|(_, genre)| genre.contains(&token))
			.map(|(index, _)| index)
			.collect();

		if matched.is_empty() {
			return Err(no_genre(&token));
		}

		member.extend(matched);
	}

	Ok((name(request, member.len()), member.into_iter().collect()))
}

fn name(request: &Request, member: usize) -> String {
	if request.genre.is_empty() {
		return format!("{member} declared");
	}

	request
		.genre
		.iter()
		.map(|genre| genre.to_lowercase())
		.collect::<Vec<_>>()
		.join(SEPARATOR)
}

fn undeclared(mbid: Source) -> miette::Report {
	miette!(
		help = "a seed carries the q it is weighted by, so it must be declared",
		"recording {mbid} is not declared"
	)
}

fn unsupported(mbid: Source) -> miette::Report {
	miette!(
		help = "nobody in the index listened to it, no cohort to reach",
		"recording {mbid} has no listener in the index"
	)
}

fn no_genre(token: &str) -> miette::Report {
	miette!(
		help = "the genre comes from the local mp3 id3 tag, not from musicbrainz",
		"no declared recording is tagged {token}"
	)
}
