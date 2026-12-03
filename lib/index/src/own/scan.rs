use std::path::Path;

use miette::IntoDiagnostic as _;
use uuid::Uuid;

use super::super::{
	play,
	shard::{self, Shard},
};

#[derive(Debug)]
pub struct Play {
	pub artist: String,
	pub mbid: Uuid,
	pub plays: u32,
	pub track: String,
}

pub(super) struct Scanned {
	pub covered: i64,
	pub play: Vec<Play>,
}

struct Tally {
	artist: Option<String>,
	covered: i64,
	mbid: String,
	plays: u32,
	track: Option<String>,
}

pub(super) fn of(db: &duckdb::Connection, dump: &Path, own: u32) -> miette::Result<Scanned> {
	shard::held(dump)?.map_or_else(
		|| {
			Ok(Scanned {
				covered: 0,
				play: Vec::new(),
			})
		},
		|held| tallied(db, &held, own).into_diagnostic().map(scanned),
	)
}

fn tallied(db: &duckdb::Connection, held: &Shard, own: u32) -> duckdb::Result<Vec<Tally>> {
	db.prepare(&format!(
		"
select
	l.recording_mbid,
	arg_max(l.recording_name, l.listened_at),
	arg_max(l.artist_name, l.listened_at),
	least(count(*), {ceiling})::uinteger,
	max(epoch(l.listened_at))::bigint
from read_parquet({shard}) l
where l.user_id = {own} and l.recording_mbid is not null
group by 1
",
		ceiling = play::CEILING,
		shard = shard::quoted(&held.path)
	))
	.map_or_else(Err, |mut statement| {
		statement
			.query_map([], tally)
			.map_or_else(Err, Iterator::collect)
	})
}

fn tally(of: &duckdb::Row<'_>) -> duckdb::Result<Tally> {
	of.get(0).map_or_else(Err, |mbid| {
		names(of).map_or_else(Err, |(track, artist)| {
			counts(of).map(|(plays, covered)| Tally {
				artist,
				covered,
				mbid,
				plays,
				track,
			})
		})
	})
}

fn names(of: &duckdb::Row<'_>) -> duckdb::Result<(Option<String>, Option<String>)> {
	of.get(1)
		.map_or_else(Err, |track| of.get(2).map(|artist| (track, artist)))
}

fn counts(of: &duckdb::Row<'_>) -> duckdb::Result<(u32, i64)> {
	of.get(3)
		.map_or_else(Err, |plays| of.get(4).map(|covered| (plays, covered)))
}

fn scanned(tally_list: Vec<Tally>) -> Scanned {
	Scanned {
		covered: tally_list
			.iter()
			.map(|tally| tally.covered)
			.fold(0, i64::max),
		play: tally_list.into_iter().filter_map(played).collect(),
	}
}

fn played(tally: Tally) -> Option<Play> {
	tally.mbid.parse().ok().map(|mbid| Play {
		artist: tally.artist.unwrap_or_default(),
		mbid,
		plays: tally.plays,
		track: tally.track.unwrap_or_default(),
	})
}
