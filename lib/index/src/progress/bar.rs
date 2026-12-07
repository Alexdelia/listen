use std::time::Duration;

use indicatif::{ProgressBar, ProgressStyle};
use listen_clock::Clock;
use miette::{IntoDiagnostic as _, WrapErr as _};

use super::{
	eta::{self, Eta},
	screen::shown,
};

const SPIN: Duration = Duration::from_millis(120);

pub(crate) const WIDTH: usize = 9;
const STEP: &str = "{pos:>4.bold.green}/{len:4.bold} {percent:>3.bold.green}%";
const WAITING_STEP: &str = "{pos:>4.dim}/{len:4.dim} {percent:>3.dim}%";
const BYTE: &str = "{bytes:>11.bold.green}/{total_bytes:11.bold} {bytes_per_sec:>12.bold.yellow}";
const WAITING_BYTE: &str = "{bytes:>11.dim}/{total_bytes:11.dim} {bytes_per_sec:>12.dim}";
const TIME: &str = "{elapsed:>5.bold.blue}|{eta:5.bold.magenta}";
pub(super) const WAITING_TIME: &str = "    -|-    ";

#[derive(Clone, Copy)]
pub(crate) enum Measure {
	Byte(u64),
	Step(u64),
}

impl Measure {
	const fn field(self) -> &'static str {
		match self {
			Self::Byte(_) => BYTE,
			Self::Step(_) => STEP,
		}
	}

	const fn total(self) -> u64 {
		match self {
			Self::Byte(total) | Self::Step(total) => total,
		}
	}

	const fn waiting_field(self) -> &'static str {
		match self {
			Self::Byte(_) => WAITING_BYTE,
			Self::Step(_) => WAITING_STEP,
		}
	}
}

pub(crate) fn waiting_bar(measure: Measure, title: &str) -> miette::Result<ProgressBar> {
	let bar = shown(ProgressBar::new(measure.total()));
	bar.set_style(style(
		&console::style(titled(title)).dim().to_string(),
		&format!("{field} {WAITING_TIME}", field = measure.waiting_field()),
		"white",
	)?);
	bar.tick();

	Ok(bar)
}

pub(crate) fn started(
	clock: &dyn Clock,
	bar: &ProgressBar,
	title: &str,
	measure: Measure,
) -> miette::Result<()> {
	let style = style(
		&titled(title),
		&format!("{field} {TIME}", field = measure.field()),
		"cyan",
	)?;

	bar.set_style(style.with_key(eta::KEY, Eta::new(clock.now())));
	bar.reset_elapsed();
	bar.enable_steady_tick(SPIN);

	Ok(())
}

fn titled(title: &str) -> String {
	format!("{title:>WIDTH$}")
}

fn style(title: &str, field: &str, color: &str) -> miette::Result<ProgressStyle> {
	ProgressStyle::with_template(&format!("{title} {{wide_bar:.{color}/white}} {field}"))
		.into_diagnostic()
		.wrap_err("failed to create progress style")
}
