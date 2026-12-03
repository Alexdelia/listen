use console::{Style, Term};

use crate::{
	declaration::Q,
	format,
	outlier::analyze::Record,
	prompt::{self, Choice},
};

const TOP_Q: Q = 4;

pub(super) enum Answer {
	Apply(Q),
	Skip,
	Play,
	Quit,
}

pub(super) fn ask(record: &Record) -> miette::Result<Answer> {
	let answer = prompt::press(&Term::stderr(), "apply", &choices(record), 'y')?;

	Ok(match answer {
		'y' => Answer::Apply(record.observed),
		'p' => Answer::Play,
		'q' => Answer::Quit,
		digit @ '0'..='4' => Answer::Apply(digit as Q - b'0'),
		_ => Answer::Skip,
	})
}

fn choices(record: &Record) -> Vec<Choice> {
	let mut choices = Vec::with_capacity(9);

	choices.push(Choice {
		key: 'y',
		label: Some("apply"),
		style: format::q_style(record.observed).bold(),
		either_case: true,
	});
	choices.push(Choice {
		key: 'n',
		label: Some("skip"),
		style: Style::new(),
		either_case: true,
	});
	choices.push(Choice {
		key: 'p',
		label: Some("play"),
		style: Style::new().cyan(),
		either_case: true,
	});

	for q in 0..=TOP_Q {
		choices.push(Choice {
			key: char::from(b'0' + q),
			label: None,
			style: format::q_style(q),
			either_case: false,
		});
	}

	choices.push(Choice {
		key: 'q',
		label: Some("quit"),
		style: Style::new().red(),
		either_case: true,
	});

	choices
}
