use std::collections::HashMap;

use duckdb::{Connection, params};
use miette::IntoDiagnostic as _;

use crate::declaration::Source;

use super::collect::Pick;

const PICK_TABLE: &str = "create or replace temp table trace_pick (mbid varchar);";

const CREDIT_QUERY: &str = "
select p.mbid, ra.artist_mbid::varchar
from trace_pick p
join recording r on r.mbid = p.mbid::uuid
join recording_artist ra using (recording_id)
order by 1, 2
";

type Credit = (String, String);

pub(in crate::recommend) fn attach(db: &Connection, pick_list: &mut [Pick]) -> miette::Result<()> {
	let mut artist = of(db, pick_list.iter().map(|pick| pick.recommendation.mbid))?;

	for pick in pick_list {
		pick.artist = artist.remove(&pick.recommendation.mbid).unwrap_or_default();
	}

	Ok(())
}

pub(super) fn of(
	db: &Connection,
	recording: impl Iterator<Item = Source>,
) -> miette::Result<HashMap<Source, Vec<Source>>> {
	db.execute_batch(PICK_TABLE)
		.and_then(|()| append(db, recording))
		.and_then(|()| credit_list(db))
		.map(group)
		.into_diagnostic()
}

fn append(db: &Connection, mut recording: impl Iterator<Item = Source>) -> duckdb::Result<()> {
	db.appender("trace_pick").map_or_else(Err, |mut appender| {
		recording
			.try_for_each(|mbid| appender.append_row(params![mbid.to_string()]))
			.map_or_else(Err, |()| appender.flush())
	})
}

fn credit_list(db: &Connection) -> duckdb::Result<Vec<Credit>> {
	db.prepare(CREDIT_QUERY).map_or_else(Err, |mut statement| {
		statement
			.query_map([], |row| {
				row.get(0).map_or_else(Err, |recording| {
					row.get(1).map(|credited| (recording, credited))
				})
			})
			.map_or_else(Err, Iterator::collect)
	})
}

fn group(credit_list: Vec<Credit>) -> HashMap<Source, Vec<Source>> {
	credit_list
		.into_iter()
		.filter_map(|(recording, credited)| recording.parse().ok().zip(credited.parse().ok()))
		.fold(HashMap::new(), |mut artist, (recorded, credited)| {
			artist.entry(recorded).or_default().push(credited);
			artist
		})
}
