use std::io::Write;

use console::style;

use crate::progress;

pub(crate) fn listed<T>(
	err: &mut dyn Write,
	read: miette::Result<T>,
	keeping: &str,
) -> miette::Result<Option<T>> {
	match read {
		Ok(published) => Ok(Some(published)),
		Err(error) => {
			progress::say(
				err,
				format!(
					"{}\n{error:?}",
					style(format!("cannot read what is published, keeping {keeping}")).dim()
				),
			)?;

			Ok(None)
		}
	}
}
