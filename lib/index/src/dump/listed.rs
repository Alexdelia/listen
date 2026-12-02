use console::style;

use crate::progress;

pub(crate) fn listed<T>(read: miette::Result<T>, keeping: &str) -> Option<T> {
	match read {
		Ok(read) => Some(read),
		Err(e) => {
			progress::say(format!(
				"{}\n{e:?}",
				style(format!("cannot read what is published, keeping {keeping}")).dim()
			));

			None
		}
	}
}
