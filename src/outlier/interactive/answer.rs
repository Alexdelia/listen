use console::{Style, Term};

use crate::{
	declaration::Quality,
	format,
	outlier::analyze::Record,
	prompt::{self, Choice},
};

const LEVEL: [(char, Quality); 5] = [('0', 0), ('1', 1), ('2', 2), ('3', 3), ('4', 4)];

pub(super) enum Answer {
	Apply(Quality),
	Play,
	Quit,
	Skip,
}

pub(super) fn ask(term: &Term, record: &Record) -> miette::Result<Answer> {
	let answer = prompt::press(term, "apply", &choices(record), 'y')?;

	Ok(match answer {
		'y' => Answer::Apply(record.observed),
		'p' => Answer::Play,
		'q' => Answer::Quit,
		other => leveled(other),
	})
}

fn leveled(pressed: char) -> Answer {
	LEVEL
		.iter()
		.find(|&&(key, _)| key == pressed)
		.map_or(Answer::Skip, |&(_, quality)| Answer::Apply(quality))
}

fn choices(record: &Record) -> Vec<Choice> {
	let mut choices = vec![
		labelled('y', "apply", format::q_style(record.observed).bold()),
		labelled('n', "skip", Style::new()),
		labelled('p', "play", Style::new().cyan()),
	];
	choices.extend(LEVEL.iter().map(|&(key, quality)| level(key, quality)));
	choices.push(labelled('q', "quit", Style::new().red()));

	choices
}

const fn labelled(key: char, label: &'static str, style: Style) -> Choice {
	Choice {
		either_case: true,
		key,
		label: Some(label),
		style,
	}
}

const fn level(key: char, quality: Quality) -> Choice {
	Choice {
		either_case: false,
		key,
		label: None,
		style: format::q_style(quality),
	}
}
