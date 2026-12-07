use std::path::Path;

use super::layout::{
	ARTIST_LINK, BUCKET, META, RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_LISTEN,
	USER_STAT, shard,
};

pub(super) fn indexed(dir: &Path) -> bool {
	scanned(dir) && dir.join(USER_STAT).exists()
}

pub(crate) fn predates_stat(dir: &Path) -> bool {
	scanned(dir) && !dir.join(USER_STAT).exists()
}

pub(crate) fn predates_listener(dir: &Path) -> bool {
	scanned(dir) && !dir.join(RECORDING_LISTENER).exists()
}

pub(crate) fn scanned(dir: &Path) -> bool {
	[RECORDING, RECORDING_ARTIST, META]
		.iter()
		.all(|part| dir.join(part).exists())
		&& bucketed(&dir.join(USER_LISTEN))
}

fn bucketed(into: &Path) -> bool {
	(0..BUCKET).all(|bucket| into.join(shard(bucket)).exists())
}

pub(crate) fn built(dir: &Path) -> bool {
	indexed(dir) && dir.join(ARTIST_LINK).exists()
}

pub(crate) fn readable(dir: &Path) -> bool {
	built(dir) && !predates_listener(dir)
}
