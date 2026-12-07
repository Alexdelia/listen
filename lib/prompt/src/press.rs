use console::{Key, Style, Term, style};
use dialoguer::theme::ColorfulTheme;
use miette::{IntoDiagnostic as _, WrapErr as _, bail};

#[derive(Debug)]
pub struct Choice {
	pub either_case: bool,
	pub key: char,
	pub label: Option<&'static str>,
	pub style: Style,
}

pub fn press(term: &Term, asked: &str, choices: &[Choice], on_enter: char) -> miette::Result<char> {
	if !term.is_term() {
		bail!(
			help = "run it from a terminal, stderr is where the question is put",
			"no terminal to read {asked} from"
		);
	}

	loop {
		if let Some(answer) = ask_once(term, asked, choices, on_enter)? {
			return Ok(answer);
		}
	}
}

fn ask_once(
	term: &Term,
	asked: &str,
	choices: &[Choice],
	on_enter: char,
) -> miette::Result<Option<char>> {
	let key = term
		.write_str(&question(asked, choices))
		.into_diagnostic()
		.wrap_err("cannot write stderr")
		.and_then(|()| {
			term.read_key()
				.into_diagnostic()
				.wrap_err("cannot read stdin")
		})?;

	let chosen = resolve(choices, on_enter, &key);
	let said = chosen.map_or_else(|| waiting(choices, &key), |answer| answer.to_string());

	term.write_line(&said)
		.into_diagnostic()
		.wrap_err("cannot write stderr")
		.map(|()| chosen)
}

pub(super) fn resolve(choices: &[Choice], on_enter: char, pressed: &Key) -> Option<char> {
	if *pressed == Key::Enter {
		return Some(on_enter);
	}
	let &Key::Char(typed) = pressed else {
		return None;
	};

	choices
		.iter()
		.find(|choice| {
			choice.key == typed || (choice.either_case && choice.key.eq_ignore_ascii_case(&typed))
		})
		.map(|choice| choice.key)
}

pub(super) fn question(asked: &str, choices: &[Choice]) -> String {
	let keys = choices
		.iter()
		.map(|choice| choice.style.apply_to(choice.key).to_string())
		.collect::<Vec<_>>()
		.join("/");

	let theme = ColorfulTheme::default();

	format!(
		"{} {} [{keys}] ",
		theme.prompt_prefix,
		theme.prompt_style.apply_to(asked)
	)
}

fn waiting(choices: &[Choice], pressed: &Key) -> String {
	let expected = choices
		.iter()
		.map(|choice| {
			let key = choice.style.apply_to(choice.key);
			choice
				.label
				.map_or_else(|| key.to_string(), |label| format!("{key} ({label})"))
		})
		.collect::<Vec<_>>()
		.join(", ");
	let name = if let &Key::Char(typed) = pressed {
		typed.to_string()
	} else {
		format!("{pressed:?}")
	};

	format!("waiting for {expected}, not '{}'", style(name).bold())
}
