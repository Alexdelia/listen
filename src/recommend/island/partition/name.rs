use std::collections::HashMap;

use crate::{format::genre_list::SEPARATOR, recommend::count::real};

pub(super) const TOKEN_IN_NAME: usize = 3;
const MIN_TOKEN_OCCURRENCE: usize = 2;
const MIN_TOKEN_SHARE: f32 = 0.05;

pub(super) fn name(genre: &[Vec<String>], island: &[Vec<usize>]) -> Vec<String> {
	let (library, tagged) = tally(&mut genre.iter());

	let wanted = island
		.iter()
		.enumerate()
		.map(|(ordinal, member)| {
			over_represented(member, genre, &library, tagged)
				.unwrap_or_else(|| format!("island {ordinal}"))
		})
		.collect();

	distinct(wanted)
}

pub(super) fn over_represented(
	member: &[usize],
	genre: &[Vec<String>],
	library: &HashMap<&str, usize>,
	tagged: usize,
) -> Option<String> {
	let (count, size) = tally(&mut member.iter().filter_map(|index| genre.get(*index)));

	if size == 0 || tagged == 0 {
		return None;
	}

	let mut ranked: Vec<(&str, f32, usize)> = count
		.into_iter()
		.filter(|&(_, occurrence)| occurrence >= MIN_TOKEN_OCCURRENCE)
		.filter_map(|(token, occurrence)| {
			library.get(token).map(|overall| {
				let share = real(occurrence) / real(size);
				let base = real(*overall) / real(tagged);

				(token, share, base, occurrence)
			})
		})
		.filter(|&(_, share, _, _)| share >= MIN_TOKEN_SHARE)
		.map(|(token, share, base, occurrence)| (token, share / base, occurrence))
		.collect();

	if ranked.is_empty() {
		return None;
	}

	ranked.sort_unstable_by(|first, second| {
		second
			.1
			.total_cmp(&first.1)
			.then(second.2.cmp(&first.2))
			.then(first.0.cmp(second.0))
	});

	Some(
		ranked
			.iter()
			.take(TOKEN_IN_NAME)
			.map(|&(token, _, _)| token)
			.collect::<Vec<_>>()
			.join(SEPARATOR),
	)
}

pub(super) fn tally<'genre>(
	row: &mut dyn Iterator<Item = &'genre Vec<String>>,
) -> (HashMap<&'genre str, usize>, usize) {
	let mut count: HashMap<&str, usize> = HashMap::new();
	let mut tagged = 0_usize;

	for token_list in row {
		if token_list.is_empty() {
			continue;
		}

		tagged = tagged.saturating_add(1);
		for token in token_list {
			let occurrence = count.entry(token.as_str()).or_default();
			*occurrence = occurrence.saturating_add(1);
		}
	}

	(count, tagged)
}

pub(super) fn distinct(name: Vec<String>) -> Vec<String> {
	let mut seen: HashMap<String, usize> = HashMap::new();

	name.into_iter()
		.map(|wanted| {
			let taken = seen.entry(wanted.clone()).or_default();
			*taken = taken.saturating_add(1);

			if *taken == 1 {
				wanted
			} else {
				format!("{wanted} {taken}")
			}
		})
		.collect()
}
