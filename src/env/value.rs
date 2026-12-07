use std::env::{self, VarError};

use listen_cache::flag;
use miette::miette;

use super::{
	dotenv::{DOTENV_FILE, read},
	var::Var,
};

pub(crate) fn get_opt(var: Var) -> Option<String> {
	read();

	present(env::var(var.key()))
}

pub(crate) fn enabled(var: Var) -> bool {
	read();

	flag::enabled(var.key())
}

pub(crate) fn enabled_unless_off(var: Var) -> bool {
	read();

	flag::enabled_or(var.key(), true)
}

pub(crate) fn get(var: Var) -> miette::Result<String> {
	read();

	required(var.key(), env::var(var.key()))
}

pub(super) fn present(found: Result<String, VarError>) -> Option<String> {
	found.ok().filter(|value| !value.is_empty())
}

pub(super) fn required(key: &str, found: Result<String, VarError>) -> miette::Result<String> {
	found.map_err(|error| {
		miette!(
			help = format!("add {key}=\"your value\" to {DOTENV_FILE}"),
			"{key} does not exist in {DOTENV_FILE}: {error}"
		)
	})
}
