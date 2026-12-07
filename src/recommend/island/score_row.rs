use std::iter;

use super::score::Candidate;

pub(super) struct Ranked {
	pub backer: i64,
	pub island: i64,
	pub listener: i64,
	pub mbid: String,
	pub plays: i64,
	pub score: f32,
}

pub(super) fn read(row: &duckdb::Row<'_>) -> duckdb::Result<Ranked> {
	row.get(0).map_or_else(Err, |island| {
		row.get(1).map_or_else(Err, |mbid| {
			row.get(2).map_or_else(Err, |score| {
				row.get(3).map_or_else(Err, |backer| {
					row.get(4).map_or_else(Err, |listener| {
						row.get(5).map(|plays| Ranked {
							backer,
							island,
							listener,
							mbid,
							plays,
							score,
						})
					})
				})
			})
		})
	})
}

pub(super) fn collected(ranked: Vec<Ranked>, island: usize) -> Vec<Vec<Candidate>> {
	let mut candidate: Vec<Vec<Candidate>> = iter::repeat_with(Vec::new).take(island).collect();

	for one in ranked {
		if let Ok(mbid) = one.mbid.parse()
			&& let Some(served) = usize::try_from(one.island)
				.ok()
				.and_then(|index| candidate.get_mut(index))
		{
			served.push(Candidate {
				backer: u32::try_from(one.backer).unwrap_or(u32::MAX),
				listener: u32::try_from(one.listener).unwrap_or(u32::MAX),
				mbid,
				plays: u64::try_from(one.plays).unwrap_or(u64::MAX),
				score: one.score,
			});
		}
	}

	candidate
}
