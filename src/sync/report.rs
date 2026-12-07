use std::{collections::HashMap, io::Write};

use console::{Style, style};
use miette::IntoDiagnostic as _;

use crate::{
	declaration::{Quality, Source},
	format,
};

use super::filter::{GroupedEntry, SyncEntry};

const LEN_REPORT_LIMIT: usize = 4;

struct Row<'entry> {
	color: Style,
	title: String,
	update: &'entry SyncEntry,
}

pub(super) fn report(out: &mut dyn Write, sync: &GroupedEntry<SyncEntry>) -> miette::Result<bool> {
	let file = single_report(
		out,
		Row {
			color: Style::new().cyan(),
			title: String::from("file"),
			update: &sync.fs,
		},
	)?;
	let quality = section(out, "q", quality_row_list(&sync.quality))?;
	let playlist = section(out, "playlist", playlist_row_list(&sync.playlist))?;

	Ok(file || quality || playlist)
}

fn quality_row_list(quality: &HashMap<Quality, SyncEntry>) -> Vec<Row<'_>> {
	let mut row_list = quality
		.iter()
		.map(|(&found, update)| (found, update))
		.collect::<Vec<_>>();
	row_list.sort_by_key(|&(found, _)| found);

	row_list
		.into_iter()
		.map(|(found, update)| Row {
			color: format::q_style(found),
			title: found.to_string(),
			update,
		})
		.collect()
}

fn playlist_row_list(playlist: &HashMap<String, SyncEntry>) -> Vec<Row<'_>> {
	let mut row_list = playlist
		.iter()
		.map(|(name, update)| Row {
			color: Style::new().cyan(),
			title: name.clone(),
			update,
		})
		.collect::<Vec<_>>();
	row_list.sort_by(|left, right| left.title.cmp(&right.title));

	row_list
}

fn section(out: &mut dyn Write, title: &str, row_list: Vec<Row<'_>>) -> miette::Result<bool> {
	if !row_list.iter().any(|row| row.update.changed()) {
		return Ok(false);
	}

	writeln!(out, "\n# {}", style(&title).bold().magenta()).into_diagnostic()?;

	let mut removed = false;
	for row in row_list {
		removed |= single_report(out, row)?;
	}

	Ok(removed)
}

fn single_report(out: &mut dyn Write, row: Row<'_>) -> miette::Result<bool> {
	if !row.update.changed() {
		return Ok(false);
	}

	writeln!(out, "{}:", row.color.bold().apply_to(&row.title)).into_diagnostic()?;
	side(out, '+', &row.update.add, &Style::new().bold().green())?;
	side(out, '-', &row.update.remove, &Style::new().bold().red())?;

	Ok(!row.update.remove.is_empty())
}

fn side(
	out: &mut dyn Write,
	sign: char,
	source_list: &[Source],
	color: &Style,
) -> miette::Result<()> {
	if source_list.len() > LEN_REPORT_LIMIT {
		return writeln!(
			out,
			"{}",
			color.apply_to(format!("{sign} {len} entry", len = source_list.len()))
		)
		.into_diagnostic();
	}

	for source in source_list {
		writeln!(out, "{}", color.apply_to(format!("{sign} {source}"))).into_diagnostic()?;
	}

	Ok(())
}
