use listen_process::Run;

use super::{link, verify};

pub(crate) fn is_song(run: &dyn Run, url: &str) -> bool {
	link::video_id(url).is_some_and(|id| {
		verify::verify(run, &id).is_ok_and(|info| info.is_some_and(|seen| seen.is_song()))
	})
}
