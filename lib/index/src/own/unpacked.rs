use console::style;
use listen_terminal::Complaint;

use crate::{
	dump::{self, Listen},
	progress,
};

pub fn unpacked() -> miette::Result<Option<String>> {
	Ok(dumped()?.map(|listen| listen.name))
}

pub(super) fn dumped() -> miette::Result<Option<Listen>> {
	let Some(listen) = dump::unpacked(&listen_cache::root()?)? else {
		return Ok(None);
	};

	if !stamped(&listen.name) {
		unstamped(&listen.name)?;
		return Ok(None);
	}

	Ok(Some(listen))
}

#[must_use]
pub fn stamped(name: &str) -> bool {
	dump::reach(name).is_ok()
}

fn unstamped(name: &str) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"{}{}{}",
			style("the unpacked dump ").yellow(),
			style(name).bold().yellow(),
			style(
				" carries no readable timestamp, \
		its listens stay out of the counts until it is fetched again"
			)
			.yellow()
		),
	)
}
