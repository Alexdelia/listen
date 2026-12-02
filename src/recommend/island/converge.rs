use std::collections::HashSet;

use console::style;
use serde::Serialize;

use crate::format::genre_list;

use super::{
	cohort::{self, Member},
	index::Index,
	partition::{self, Island, Terrain},
	rank,
	score::{self, Candidate, Tuning},
	seed::Library,
};

const ROUND: usize = 3;

pub(super) struct Found {
	pub island: Vec<Island>,
	pub cohort: Vec<Vec<Member>>,
	pub candidate: Vec<Vec<Candidate>>,
}

impl Found {
	pub(super) fn barren(&self) -> Vec<usize> {
		self.candidate
			.iter()
			.enumerate()
			.filter(|(_, candidate)| candidate.is_empty())
			.map(|(island, _)| island)
			.collect()
	}

	pub(super) fn seed(&self, barren: &[usize]) -> Vec<usize> {
		barren
			.iter()
			.filter_map(|island| self.island.get(*island))
			.flat_map(|island| island.member.iter().copied())
			.collect()
	}

	pub(super) fn live(self) -> Self {
		let mut island = Vec::new();
		let mut cohort = Vec::new();
		let mut candidate = Vec::new();

		for ((one, member), served) in self
			.island
			.into_iter()
			.zip(self.cohort)
			.zip(self.candidate)
			.filter(|(_, candidate)| !candidate.is_empty())
		{
			island.push(one);
			cohort.push(member);
			candidate.push(served);
		}

		Self {
			island,
			cohort,
			candidate,
		}
	}
}

#[derive(Serialize)]
pub(super) struct Glance {
	pub name: String,
	pub seed: usize,
	pub user: usize,
	pub candidate: usize,
}

#[derive(Serialize)]
pub(super) struct Round {
	pub island: Vec<Glance>,
	pub next_without: Option<usize>,
}

impl Round {
	pub(super) fn of(found: &Found, next_without: Option<usize>) -> Self {
		Self {
			island: found
				.island
				.iter()
				.zip(&found.cohort)
				.zip(&found.candidate)
				.map(|((island, cohort), candidate)| Glance {
					name: island.name.clone(),
					seed: island.member.len(),
					user: cohort.len(),
					candidate: candidate.len(),
				})
				.collect(),
			next_without,
		}
	}
}

pub(super) struct Converged {
	pub found: Found,
	pub round: Vec<Round>,
}

pub(super) fn narrowed(found: Found) -> Converged {
	let round = vec![Round::of(&found, None)];

	Converged {
		found: found.live(),
		round,
	}
}

pub(super) fn raise(
	index: &Index,
	library: &Library,
	island: Vec<Island>,
	tuning: Tuning,
) -> miette::Result<Found> {
	let cohort: Vec<Vec<Member>> = island
		.iter()
		.map(|island| cohort::of(library, island, cohort::SIZE))
		.collect();

	let (island, cohort) = rank::by_promise(island, cohort, library);
	let candidate = score::of(index, &cohort, tuning)?;

	Ok(Found {
		island,
		cohort,
		candidate,
	})
}

pub(super) fn of(
	index: &Index,
	library: &Library,
	terrain: &Terrain,
	granularity: f64,
	tuning: Tuning,
) -> miette::Result<Converged> {
	let mut without: HashSet<usize> = HashSet::new();
	let mut round = Vec::new();

	loop {
		let island = partition::of(terrain, granularity, &without);
		let found = raise(index, library, island, tuning)?;
		let barren = found.barren();

		if barren.is_empty() {
			round.push(Round::of(&found, None));
			return Ok(Converged { found, round });
		}

		let seed = found.seed(&barren);
		let last = round.len() + 1 == ROUND
			|| seed.is_empty()
			|| without.len() + seed.len() >= library.seed.len();

		if last {
			round.push(Round::of(&found, None));
			return Ok(Converged {
				found: found.live(),
				round,
			});
		}

		without.extend(seed);
		round.push(Round::of(&found, Some(without.len())));
	}
}

pub(super) fn print(round: &[Round]) {
	for round in round {
		let barren: Vec<&Glance> = round
			.island
			.iter()
			.filter(|glance| glance.candidate == 0)
			.collect();

		say(&barren);

		if let Some(without) = round.next_without {
			again(without);
		}
	}
}

fn say(barren: &[&Glance]) {
	let width = barren
		.iter()
		.map(|glance| genre_list::width(&glance.name))
		.max()
		.unwrap_or_default();

	for glance in barren {
		println!(
			"{name}{pad} {} {:>4} {} {:>4} {}",
			style("no candidate").yellow(),
			style(&glance.user).cyan(),
			style("user").dim().cyan(),
			style(&glance.seed).green(),
			style("seed").dim().green(),
			name = genre_list::text(&glance.name),
			pad = genre_list::pad(&glance.name, width)
		);
	}
}

fn again(seed: usize) {
	println!(
		"{} {} {}\n",
		style("re-partitioning without").dim(),
		style(&seed).green(),
		style("seed").dim()
	);
}
