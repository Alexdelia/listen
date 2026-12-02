use console::{Key, Style, Term, style};
use dialoguer::theme::ColorfulTheme;
use miette::{IntoDiagnostic, WrapErr, bail};

pub struct Choice {
	pub key: char,
	pub label: Option<&'static str>,
	pub style: Style,
	pub either_case: bool,
}

pub fn press(asked: &str, choices: &[Choice], on_enter: char) -> miette::Result<char> {
	pressed(&Term::stderr(), asked, choices, on_enter)
}

pub(super) fn pressed(
	term: &Term,
	asked: &str,
	choices: &[Choice],
	on_enter: char,
) -> miette::Result<char> {
	if !term.is_term() {
		bail!(
			help = "run it from a terminal, stderr is where the question is put",
			"no terminal to read {asked} from"
		);
	}

	loop {
		term.write_str(&question(asked, choices))
			.into_diagnostic()
			.wrap_err("cannot write stderr")?;

		let pressed = term
			.read_key()
			.into_diagnostic()
			.wrap_err("cannot read stdin")?;

		let chosen = resolve(choices, on_enter, &pressed);
		let said = chosen.map_or_else(|| waiting(choices, &pressed), |key| key.to_string());
		term.write_line(&said)
			.into_diagnostic()
			.wrap_err("cannot write stderr")?;

		if let Some(key) = chosen {
			return Ok(key);
		}
	}
}

pub(super) fn resolve(choices: &[Choice], on_enter: char, pressed: &Key) -> Option<char> {
	match pressed {
		Key::Enter => Some(on_enter),
		Key::Char(pressed) => choices
			.iter()
			.find(|choice| {
				choice.key == *pressed
					|| (choice.either_case && choice.key.eq_ignore_ascii_case(pressed))
			})
			.map(|choice| choice.key),
		_ => None,
	}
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
	let pressed = match pressed {
		Key::Char(pressed) => pressed.to_string(),
		other => format!("{other:?}"),
	};

	format!("waiting for {expected}, not '{}'", style(pressed).bold())
}
