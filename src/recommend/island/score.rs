use miette::IntoDiagnostic as _;
use serde::Serialize;

use crate::declaration::Source;

use super::{
	super::known_artist,
	cohort::Member,
	enlist::enlist,
	index::Index,
	score_row::{self, collected},
	score_sql,
};

pub(super) const MIN_BACKER: u32 = 5;

pub(super) const MIN_DISTINCT_BACKER: u32 = 3;

pub(super) const PER_ISLAND: usize = 200;

#[derive(Clone, Copy)]
pub(super) struct Tuning {
	pub allow_known_artist: bool,
	pub backing: Backing,
	pub damp: f32,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Backing {
	Head,
	Reach,
}

impl Backing {
	fn most_a_backer_counts(self) -> f64 {
		match self {
			Self::Head => 1.0,
			Self::Reach => f64::from(MIN_BACKER) / f64::from(MIN_DISTINCT_BACKER),
		}
	}
}

pub(super) struct Candidate {
	pub backer: u32,
	pub listener: u32,
	pub mbid: Source,
	pub plays: u64,
	pub score: f32,
}

pub(super) fn of(
	index: &Index,
	cohort: &[Vec<Member>],
	tuning: Tuning,
) -> miette::Result<Vec<Vec<Candidate>>> {
	known_artist::declare(&index.db, tuning.allow_known_artist)
		.map_or_else(Err, |()| enlist(index, cohort))
		.map_or_else(Err, |()| query(index, cohort.len(), tuning))
}

fn query(index: &Index, island: usize, tuning: Tuning) -> miette::Result<Vec<Vec<Candidate>>> {
	index
		.db
		.prepare(score_sql::RANKED)
		.into_diagnostic()
		.map_or_else(Err, |mut statement| {
			statement
				.query_map(
					duckdb::params![
						tuning.backing.most_a_backer_counts(),
						MIN_BACKER,
						tuning.damp,
						i64::try_from(PER_ISLAND).unwrap_or(i64::MAX)
					],
					score_row::read,
				)
				.into_diagnostic()
				.map_or_else(Err, |ranked| {
					ranked.collect::<Result<Vec<_>, _>>().into_diagnostic()
				})
		})
		.map(|ranked| collected(ranked, island))
}
