use std::{fs, sync::Arc};

use listen_process::test_support::Script;
use miette::miette;

use crate::sync::{fetch::Fetching, test_support::Scratch};

pub(in crate::sync) fn fetching(
	scratch: &Scratch,
	script: &Arc<Script>,
	gain_ready: bool,
) -> Fetching {
	let recording_dir = scratch.path().join("recording");
	fs::create_dir_all(&recording_dir).expect("the recording dir is created");

	Fetching {
		cache_root: Ok(scratch.path().join("cache")),
		client_id: Box::new(|| Err(miette!("no client id"))),
		gain_ready,
		is_song: Box::new(|url| url.ends_with("song")),
		recording_dir,
		run: Arc::<Script>::clone(script),
	}
}
