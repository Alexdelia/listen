use std::path::Path;

use chrono::Utc;
use console::style;
use listen_terminal::Complaint;

use super::{
	super::{board::Board, index::Meta, keep, progress, query},
	artist, recording, recording_listener,
	stage::Stage,
	user_listen, user_stat,
	work::{self, Reach},
};

pub(super) fn merge(
	db: &duckdb::Connection,
	board: &Board<'_, Stage>,
	dir: &Path,
	work: &Path,
	held: &Meta,
	reach: Reach,
) -> miette::Result<()> {
	announce(&reach)?;

	let merge = work::merging(dir, work, &reach.covered)?;

	let recording = recording::of(db, board, &merge)?;
	artist::of(db, board, &merge, &recording)?;
	let row = user_listen::of(db, board, &merge, &recording)?;
	recording_listener::of(db, board, &merge)?;
	let user = user_stat::of(db, board, &merge)?;

	let meta = Meta {
		built: Utc::now().date_naive().to_string(),
		dump: held.dump.clone(),
		own: held.own,
		reached: Some(reach.covered),
		through: reach.through,
		gap: reach.gap,
		absorbed: held.absorbed + reach.absorbed,
		user,
		recording: query::count(db, &recording)?,
		user_listen: row,
	};

	work::publish(&merge.into, dir, &meta)?;
	work::release(&mut Complaint, work, keep::requested())?;

	progress::say(
		&mut Complaint,
		format!(
			"{}{}",
			style("index absorbed up to ").green(),
			style(meta.covered()).bold().green()
		),
	)?;

	Ok(())
}

fn announce(reach: &Reach) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"\n{}{}{}\n",
			style("merging ").dim(),
			style(reach.absorbed).dim().bold(),
			style(" absorbed dump into the index").dim()
		),
	)
}
