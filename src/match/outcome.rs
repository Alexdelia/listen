pub(super) enum Outcome {
	Declared { url: Option<String> },
	Declined,
}

impl Outcome {
	pub(super) fn of(declared: bool, url: Option<&str>) -> Self {
		if declared {
			Self::Declared {
				url: url.map(str::to_owned),
			}
		} else {
			Self::Declined
		}
	}
}
