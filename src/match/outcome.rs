use super::Pending;

pub(super) enum Outcome<'pending> {
	Declared {
		pending: Option<Box<dyn Pending + 'pending>>,
		url: Option<String>,
	},
	Declined,
}

impl<'pending> Outcome<'pending> {
	pub(super) fn of(
		declared: bool,
		url: Option<&str>,
		pending: Option<Box<dyn Pending + 'pending>>,
	) -> Self {
		if declared {
			Self::Declared {
				pending,
				url: url.map(str::to_owned),
			}
		} else {
			Self::Declined
		}
	}
}
