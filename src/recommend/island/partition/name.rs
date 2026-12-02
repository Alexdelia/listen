use std::collections::HashMap;

use crate::format::genre_list::SEPARATOR;

use super::super::real;

pub(super) const TOKEN_IN_NAME: usize = 3;
const MIN_TOKEN_OCCURRENCE: usize = 2;
const MIN_TOKEN_SHARE: f32 = 0.05;

pub(super) fn name(genre: &[Vec<String>], member: &[Vec<usize>]) -> Vec<String> {
	let (library, tagged) = tally(genre.iter());

	let name = member
		.iter()
		.enumerate()
		.map(|(island, member)| {
			over_represented(member, genre, &library, tagged)
				.unwrap_or_else(|| format!("island {island}"))
		})
		.collect();

	distinct(name)
}

pub(super) fn over_represented(
	member: &[usize],
	genre: &[Vec<String>],
	library: &HashMap<&str, usize>,
	tagged: usize,
) -> Option<String> {
	let (count, size) = tally(member.iter().filter_map(|member| genre.get(*member)));

	if size == 0 || tagged == 0 {
		return None;
	}

	let mut ranked: Vec<(&str, f32, usize)> = count
		.into_iter()
		.filter(|(_, count)| *count >= MIN_TOKEN_OCCURRENCE)
		.filter_map(|(token, count)| {
			let overall = library.get(token)?;
			let share = real::of(count) / real::of(size);
			let base = real::of(*overall) / real::of(tagged);

			if share < MIN_TOKEN_SHARE {
				return None;
			}

			Some((token, share / base, count))
		})
		.collect();

	if ranked.is_empty() {
		return None;
	}

	ranked.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(b.2.cmp(&a.2)).then(a.0.cmp(b.0)));

	Some(
		ranked
			.iter()
			.take(TOKEN_IN_NAME)
			.map(|(token, _, _)| *token)
			.collect::<Vec<_>>()
			.join(SEPARATOR),
	)
}

pub(super) fn tally<'a>(
	genre: impl Iterator<Item = &'a Vec<String>>,
) -> (HashMap<&'a str, usize>, usize) {
	let mut count: HashMap<&str, usize> = HashMap::new();
	let mut tagged = 0;

	for genre in genre {
		if genre.is_empty() {
			continue;
		}

		tagged += 1;
		for token in genre {
			*count.entry(token.as_str()).or_default() += 1;
		}
	}

	(count, tagged)
}

pub(super) fn distinct(name: Vec<String>) -> Vec<String> {
	let mut seen: HashMap<String, usize> = HashMap::new();

	name.into_iter()
		.map(|name| {
			let taken = seen.entry(name.clone()).or_default();
			*taken += 1;

			if *taken == 1 {
				name
			} else {
				format!("{name} {taken}")
			}
		})
		.collect()
}
