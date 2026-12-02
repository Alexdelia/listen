use std::fs::File;

use console::{Key, Style, Term, strip_ansi_codes};
use dialoguer::theme::ColorfulTheme;

use crate::{Choice, answered, checked, pressed, question, resolve, said, typed};

fn no_terminal() -> Term {
	let null = || {
		File::options()
			.read(true)
			.write(true)
			.open("/dev/null")
			.expect("/dev/null opens")
	};

	Term::read_write_pair(null(), null())
}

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

#[test]
fn a_checkbox_with_no_terminal_to_read_refuses_instead_of_failing_mid_draw() {
	let e = checked(&no_terminal(), "genre", &[String::from("pop")])
		.expect_err("no terminal is refused");

	assert!(format!("{e:?}").contains("no terminal"));
}

#[test]
fn an_answer_is_reported_as_what_it_resolved_to() {
	let reported = answered(&ColorfulTheme::default(), "declare", &said(false));

	assert_eq!(strip_ansi_codes(&reported), "✔ declare · no");
}

#[test]
fn a_typed_line_is_trimmed() {
	assert_eq!(typed("  abc123 \n"), Ok("abc123"));
}

#[test]
fn a_blank_line_is_refused() {
	assert!(typed("   ").is_err());
	assert!(typed("").is_err());
}
