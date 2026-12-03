use std::io::Write;

use chrono::{DateTime, Utc};
use console::style;
use listen_clock::Clock;

use super::{
	super::{board::Board, index::Meta, progress, query},
	artist,
	held::Held,
	recording, recording_listener,
	stage::Stage,
	user_listen, user_stat,
	work::{self, Reach},
};

pub(super) fn merge(
	db: &duckdb::Connection,
	board: &Board<'_, Stage>,
	held: &Held<'_>,
	reach: Reach,
	clock: &dyn Clock,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	announce(err, &reach)?;

	let merge = work::merging(held.index, held.work, &reach.covered)?;

	let recording = recording::of(db, board, &merge)?;
	artist::of(db, board, &merge, &recording)?;
	let row = user_listen::of(db, board, &merge, &recording)?;
	recording_listener::of(db, board, &merge)?;
	let user = user_stat::of(db, board, &merge)?;

	let meta = Meta {
		built: DateTime::<Utc>::from(clock.system())
			.date_naive()
			.to_string(),
		dump: held.meta.dump.clone(),
		own: held.meta.own,
		reached: Some(reach.covered),
		through: reach.through,
		gap: reach.gap,
		absorbed: held.meta.absorbed.saturating_add(reach.absorbed),
		user,
		recording: query::count(db, &recording)?,
		user_listen: row,
	};

	work::publish(&merge.into, held.index, &meta)?;
	work::release(err, held.work, keep)?;

	progress::say(
		err,
		format!(
			"{}{}",
			style("index absorbed up to ").green(),
			style(meta.covered()).bold().green()
		),
	)
}

fn announce(err: &mut dyn Write, reach: &Reach) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"\n{}{}{}\n",
			style("merging ").dim(),
			style(reach.absorbed).dim().bold(),
			style(" absorbed dump into the index").dim()
		),
	)
}
