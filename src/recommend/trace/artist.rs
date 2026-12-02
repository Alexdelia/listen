use std::collections::HashMap;

use miette::IntoDiagnostic;

use crate::declaration::Source;

use super::collect::Pick;

pub(in crate::recommend) fn attach(
	db: &duckdb::Connection,
	pick: &mut [Pick],
) -> miette::Result<()> {
	let mut artist = of(db, pick.iter().map(|pick| pick.recommendation.mbid))?;

	for pick in pick {
		pick.artist = artist.remove(&pick.recommendation.mbid).unwrap_or_default();
	}

	Ok(())
}

pub(super) fn of(
	db: &duckdb::Connection,
	recording: impl Iterator<Item = Source>,
) -> miette::Result<HashMap<Source, Vec<Source>>> {
	db.execute_batch("create or replace temp table trace_pick (mbid varchar);")
		.into_diagnostic()?;
	{
		let mut appender = db.appender("trace_pick").into_diagnostic()?;
		for mbid in recording {
			appender
				.append_row(duckdb::params![mbid.to_string()])
				.into_diagnostic()?;
		}
		appender.flush().into_diagnostic()?;
	}

	let mut statement = db
		.prepare(
			r"
select p.mbid, ra.artist_mbid::varchar
from trace_pick p
join recording r on r.mbid = p.mbid::uuid
join recording_artist ra using (recording_id)
order by 1, 2
",
		)
		.into_diagnostic()?;
	let mut row = statement.query([]).into_diagnostic()?;
	let mut artist: HashMap<Source, Vec<Source>> = HashMap::new();

	while let Some(row) = row.next().into_diagnostic()? {
		let recording: String = row.get(0).into_diagnostic()?;
		let credited: String = row.get(1).into_diagnostic()?;

		let (Ok(recording), Ok(credited)) = (recording.parse(), credited.parse()) else {
			continue;
		};

		artist.entry(recording).or_default().push(credited);
	}

	Ok(artist)
}
