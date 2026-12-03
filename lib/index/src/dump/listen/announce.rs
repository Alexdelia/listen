use std::io::Write;

use console::style;

use super::super::super::progress;

pub(super) fn announce(
	err: &mut dyn Write,
	dump: &str,
	reason: &str,
	size: u64,
) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"\n{}{}{}{}{}{}{}",
			style("listen dump ").dim(),
			style(dump).dim().bold(),
			style(": ").dim(),
			style(progress::bytes(size)).dim().bold().yellow(),
			style(", ").dim(),
			style(format!("+{size}", size = progress::bytes(size)))
				.dim()
				.bold()
				.yellow(),
			style(" unpacked, deleted once index built").dim()
		),
	)?;

	progress::say(err, style(reason).dim().to_string())
}
