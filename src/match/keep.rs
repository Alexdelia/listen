use listen_process::Run;

use crate::open;

use super::{declare::declare, desk::Desk, find::Found, measured::Measured, output};

pub(super) fn run(
	run: &dyn Run,
	desk: &mut Desk<'_>,
	measured: &Measured<'_>,
	song: Option<&Found>,
) -> miette::Result<bool> {
	if let Some(found) = song {
		output::found(desk.out, found, measured.length)?;

		if desk.recommend {
			open::open(run, &found.url)?;
		}
	}

	declare(desk, measured.mbid)
}
