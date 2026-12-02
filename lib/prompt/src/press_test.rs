use console::{Key, Style, strip_ansi_codes};

use crate::{
	press::{Choice, pressed, question, resolve},
	test_support::no_terminal::no_terminal,
};

fn choices() -> Vec<Choice> {
	let mut choices = vec![
		Choice {
			key: 'y',
			label: Some("apply"),
			style: Style::new().green(),
			either_case: true,
		},
		Choice {
			key: 'n',
			label: Some("skip"),
			style: Style::new(),
			either_case: true,
		},
		Choice {
			key: 'p',
			label: Some("play"),
			style: Style::new().cyan(),
			either_case: true,
		},
	];
	choices.extend(('0'..='4').map(|key| Choice {
		key,
		label: None,
		style: Style::new(),
		either_case: false,
	}));
	choices.push(Choice {
		key: 'q',
		label: Some("quit"),
		style: Style::new().red(),
		either_case: true,
	});

	choices
}

#[test]
fn enter_takes_the_default() {
	assert_eq!(resolve(&choices(), 'y', &Key::Enter), Some('y'));
}

#[test]
fn a_key_answering_either_case_takes_both() {
	assert_eq!(resolve(&choices(), 'y', &Key::Char('Y')), Some('y'));
	assert_eq!(resolve(&choices(), 'y', &Key::Char('y')), Some('y'));
}

#[test]
fn a_digit_only_matches_itself() {
	assert_eq!(resolve(&choices(), 'y', &Key::Char('3')), Some('3'));
	assert_eq!(resolve(&choices(), 'y', &Key::Char('9')), None);
}

#[test]
fn the_question_lists_every_key() {
	assert_eq!(
		strip_ansi_codes(&question("apply", &choices())),
		"? apply [y/n/p/0/1/2/3/4/q] "
	);
}

#[test]
fn a_prompt_with_no_terminal_to_read_refuses_instead_of_asking_forever() {
	assert!(pressed(&no_terminal(), "apply", &choices(), 'y').is_err());
}
