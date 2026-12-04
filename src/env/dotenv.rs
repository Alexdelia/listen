use std::{path::PathBuf, sync::OnceLock};

use miette::miette;

pub(super) const DOTENV_FILE: &str = ".env";

static DOTENV: OnceLock<Option<String>> = OnceLock::new();

pub(crate) fn read() {
	let _: Option<&String> = complaint();
}

pub(crate) fn load() -> miette::Result<()> {
	refusal(complaint().map(String::as_str))
}

pub(super) fn refusal(reason: Option<&str>) -> miette::Result<()> {
	reason.map_or(Ok(()), |text| {
		Err(miette!(
			help = format!("please copy .env.example to {DOTENV_FILE} and fill in the values"),
			"{DOTENV_FILE}: {text}"
		))
	})
}

fn complaint() -> Option<&'static String> {
	DOTENV
		.get_or_init(|| complaint_of(dotenvy::dotenv()))
		.as_ref()
}

pub(super) fn complaint_of(loaded: Result<PathBuf, dotenvy::Error>) -> Option<String> {
	loaded.err().map(|error| error.to_string())
}
