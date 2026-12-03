use std::{
	env,
	ffi::OsString,
	path::{Path, PathBuf},
};

use miette::miette;

const APP: &str = "declarative_listen";

const XDG_CACHE_HOME: &str = "XDG_CACHE_HOME";
const HOME: &str = "HOME";

pub fn root() -> miette::Result<PathBuf> {
	cache_home().map(|home| home.join(APP))
}

pub fn path(subdir: &str, name: &str, ext: &str) -> miette::Result<PathBuf> {
	root().map(|root| root.join(subdir).join(name).with_extension(ext))
}

fn cache_home() -> miette::Result<PathBuf> {
	cache_home_by(env::var_os(XDG_CACHE_HOME), env::var_os(HOME))
}

pub(super) fn cache_home_by(
	xdg_var: Option<OsString>,
	home_var: Option<OsString>,
) -> miette::Result<PathBuf> {
	if let Some(xdg) = non_empty(xdg_var).map(PathBuf::from)
		&& xdg.is_absolute()
	{
		return Ok(xdg);
	}

	let Some(home) = non_empty(home_var) else {
		return Err(miette!(
			help = format!("set {XDG_CACHE_HOME} or {HOME}"),
			"cannot locate a cache directory"
		));
	};

	Ok(Path::new(&home).join(".cache"))
}

fn non_empty(var: Option<OsString>) -> Option<OsString> {
	var.filter(|value| !value.is_empty())
}
