use std::fmt;

use crate::{
	declaration::{Q_MAX, Quality},
	format::q_style,
	prompt,
};

use super::{declared, desk::Desk, output};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Answer {
	Declare(Option<Quality>),
	Decline,
}

impl fmt::Display for Answer {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match *self {
			Self::Declare(None) => write!(f, "{}", prompt::said(true)),
			Self::Declare(Some(quality)) => {
				write!(f, "{}", q_style(quality).apply_to(format!("q{quality}")))
			}
			Self::Decline => write!(f, "{}", prompt::said(false)),
		}
	}
}

pub(crate) fn declare(desk: &mut Desk<'_>, mbid: &str) -> miette::Result<bool> {
	if let Some(written) = declared::q_of(desk.declaration, mbid)? {
		output::already_declared(desk.out, &written)?;
		return Ok(true);
	}

	let quality = if desk.recommend {
		match prompt::parsed(desk.term, &format!("declare {}", hint()), answer)? {
			Answer::Declare(given) => given,
			Answer::Decline => return Ok(false),
		}
	} else {
		None
	};

	output::entry(desk.declaration, mbid, quality)?;

	Ok(true)
}

pub(super) fn hint() -> String {
	let every_q = (0..=Q_MAX)
		.map(|quality| q_style(quality).apply_to(quality).to_string())
		.collect::<Vec<_>>()
		.join("/");

	format!(
		"[{}/{}/{every_q}]",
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
		.parse::<Quality>()
		.ok()
		.filter(|quality| *quality <= Q_MAX)
		.map(|quality| Answer::Declare(Some(quality)))
		.ok_or_else(|| format!("expected y, n or a q in 0..={Q_MAX}, not '{input}'"))
}
