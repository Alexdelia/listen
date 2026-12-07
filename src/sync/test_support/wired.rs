use std::io::Write;

use miette::{IntoDiagnostic as _, miette};

use crate::sync::wiring::Wiring;

pub(in crate::sync) const NO_CREDENTIAL: &str = "no credential";

pub(in crate::sync) fn wired(rating: bool) -> Wiring {
	Wiring {
		credential: |err: &mut dyn Write| {
			writeln!(err, "{NO_CREDENTIAL}")
				.into_diagnostic()
				.map(|()| None)
		},
		env: |var| Err(miette!("no {}", var.key())),
		is_song: |_run, _url| true,
		rating,
	}
}
