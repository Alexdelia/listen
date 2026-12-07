use std::{io::Write, path::Path};

use console::{Style, style};
use miette::IntoDiagnostic as _;

use crate::{format, library, outlier::analyze::Record};

pub(in crate::outlier) fn outlier_header(out: &mut dyn Write, count: usize) -> miette::Result<()> {
	writeln!(
		out,
		"\n{} {}",
		style(&count).bold().magenta(),
		style("outlier").magenta()
	)
	.into_diagnostic()
}

pub(super) fn outlier(
	out: &mut dyn Write,
	record_list: &[Record],
	recording_dir: &Path,
) -> miette::Result<()> {
	outlier_header(out, record_list.len())?;

	if record_list.is_empty() {
		return writeln!(out, "none").into_diagnostic();
	}

	for record in record_list {
		line(out, record, recording_dir)?;
	}

	Ok(())
}

pub(in crate::outlier) fn line(
	out: &mut dyn Write,
	record: &Record,
	recording_dir: &Path,
) -> miette::Result<()> {
	writeln!(out, "{}", rendered(record, recording_dir)).into_diagnostic()
}

pub(super) fn rendered(record: &Record, recording_dir: &Path) -> String {
	let arrow = if record.observed < record.declared {
		Style::new().red()
	} else {
		Style::new().green()
	};

	let listen = if record.listen == 0 {
		Style::new().bold().red()
	} else {
		Style::new().bold()
	};

	let observed = format::q_style(record.observed);

	format!(
		"{}{}{}{:>4}{}{:<4} {:.4} {} {}",
		format::q_style(record.declared)
			.bold()
			.apply_to(record.declared),
		arrow.bold().apply_to("->"),
		observed.clone().bold().apply_to(record.observed),
		listen.apply_to(record.listen),
		style("/").dim(),
		style(record.days).cyan(),
		observed.apply_to(record.rate),
		style(record.mbid).dim(),
		library::tag::label_in(recording_dir, record.mbid),
	)
}
