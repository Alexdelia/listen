use std::{fmt, path::Path};

use console::Term;

use crate::{
	declaration::{Q, Q_MAX},
	format::q_style,
	prompt,
};

use super::{declared, output};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Answer {
	Declare(Option<Q>),
	Decline,
}

impl fmt::Display for Answer {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Declare(None) => write!(f, "{}", prompt::said(true)),
			Self::Declare(Some(q)) => write!(f, "{}", q_style(*q).apply_to(format!("q{q}"))),
			Self::Decline => write!(f, "{}", prompt::said(false)),
		}
	}
}

pub(crate) fn declare(path: &Path, mbid: &str) -> miette::Result<bool> {
	run(path, mbid, true)
}

pub(super) fn run(path: &Path, mbid: &str, recommend: bool) -> miette::Result<bool> {
	if let Some(q) = declared::q(path, mbid)? {
		output::already_declared(&q);
		return Ok(true);
	}

	let q = if recommend {
		match prompt::parsed(&Term::stderr(), &format!("declare {}", hint()), answer)? {
			Answer::Declare(q) => q,
			Answer::Decline => return Ok(false),
		}
	} else {
		None
	};

	output::entry(path, mbid, q)?;

	Ok(true)
}

pub(super) fn hint() -> String {
	let q = (0..=Q_MAX)
		.map(|q| q_style(q).apply_to(q).to_string())
		.collect::<Vec<_>>()
		.join("/");

	format!(
		"[{}/{}/{q}]",
		prompt::YES.apply_to("Y"),
		prompt::NO.apply_to("n")
	)
}

pub(super) fn answer(input: &str) -> Result<Answer, String> {
	match input.to_ascii_lowercase().as_str() {
		"" | "y" | "yes" => return Ok(Answer::Declare(None)),
		"n" | "no" => return Ok(Answer::Decline),
		_ => {}
	}

	input
		.parse::<Q>()
		.ok()
		.filter(|q| *q <= Q_MAX)
		.map(|q| Answer::Declare(Some(q)))
		.ok_or_else(|| format!("expected y, n or a q in 0..={Q_MAX}, not '{input}'"))
}
