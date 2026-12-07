use std::io::{self, Write};

use console::style;
use miette::IntoDiagnostic as _;

use crate::declaration::Quality;

use super::{
	band::{Band, band},
	calibrate::Calibration,
	spearman::spearman,
};

pub(super) fn print(
	point: &[(Quality, f32)],
	calibration: Calibration,
	out: &mut dyn Write,
) -> miette::Result<()> {
	heading(point, calibration, out)
		.and_then(|()| {
			band(point)
				.iter()
				.enumerate()
				.try_for_each(|(number, one)| row(number, one, calibration, out))
		})
		.into_diagnostic()
}

fn heading(
	point: &[(Quality, f32)],
	calibration: Calibration,
	out: &mut dyn Write,
) -> io::Result<()> {
	writeln!(
		out,
		"{} {}  {} {:.2}  {calibration}",
		style(&point.len()).bold(),
		style("rated picks").dim(),
		style("spearman").dim(),
		style(&spearman(point)).yellow()
	)
	.and_then(|()| {
		writeln!(
			out,
			"{}",
			style("band    n  raw  expected  actual   q0  q2+").dim()
		)
	})
}

fn row(number: usize, one: &Band, calibration: Calibration, out: &mut dyn Write) -> io::Result<()> {
	writeln!(
		out,
		"{number:>4}  {count:>3}  {raw:>3.0}  {expected:>8.0}  {actual:>6.0}  {q0:>3.0}% {liked:>3.0}%",
		number = number.saturating_add(1),
		count = one.count,
		raw = one.raw,
		expected = calibration.expected(one.raw),
		actual = one.actual,
		q0 = one.q0 * 100.0,
		liked = one.liked * 100.0,
	)
}
