use console::style;
use listen_terminal::Complaint;

use crate::progress;

pub(crate) fn listed<T>(read: miette::Result<T>, keeping: &str) -> miette::Result<Option<T>> {
	match read {
		Ok(read) => Ok(Some(read)),
		Err(e) => {
			progress::say(
				&mut Complaint,
				format!(
					"{}\n{e:?}",
					style(format!("cannot read what is published, keeping {keeping}")).dim()
				),
			)?;

			Ok(None)
		}
	}
}
