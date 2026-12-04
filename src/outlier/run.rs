use std::path::Path;

use console::Term;
use listen_terminal::Screen;

use crate::{declaration::parse, library};

use super::{age, analyze, interactive, listened::listened, meta, render};

pub(crate) fn run(
	path: &Path,
	username: Option<&str>,
	refresh: bool,
	interactive: bool,
	api: bool,
) -> miette::Result<()> {
	let username = crate::cache::username::resolve(
		&crate::cache::root()?,
		&Term::stderr(),
		&mut Screen,
		username,
	)?;

	let list = parse::parse(path)?;
	let listened = listened(&username, refresh, api)?;
	let age = age::days_since_added(path)?;
	let meta = meta::declared(&list);

	let analysis = analyze::analyze(&list, &listened.count, &age, &meta, &listened.covered);

	if interactive {
		return interactive::run(&analysis, path, &username);
	}

	render::render(&analysis, &username, Path::new(library::recording::DIR));

	Ok(())
}
