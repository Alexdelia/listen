use std::{collections::HashMap, fs, sync::Arc};

use async_std::channel::{self, Receiver};
use listen_agent::test_support::Answer;
use listen_process::test_support::Script;

use crate::{
	declaration::Source,
	endpoint::test_support::Local,
	library::recording::path_in,
	sync::{
		channel::Status,
		fetch_crew::FetchCrew,
		filter::{GroupedEntry, SyncEntry},
		process::process,
		rate::Pending,
		test_support::{client, exited, fetching, source, wire},
	},
	test_support::Scratch,
};

fn fetch_crew(local: &Local, scratch: &Scratch, script: &Arc<Script>) -> FetchCrew {
	FetchCrew {
		agent: local.agent.clone(),
		endpoint: local.endpoint.clone(),
		fetching: fetching(scratch, script, false),
		limiter: Arc::clone(&local.limiter),
		playlist_dir: scratch.path().join("playlist"),
	}
}

fn entry(add: Vec<Source>, remove: Vec<Source>) -> SyncEntry {
	SyncEntry { add, remove }
}

fn reported(rx: &Receiver<Status>) -> Vec<(String, bool)> {
	let mut reported = Vec::new();
	while let Ok(status) = rx.recv_blocking() {
		reported.push((format!("{:?}", status.action), status.status.is_ok()));
	}
	reported.sort();

	reported
}

fn said(action: &str, ok: bool) -> (String, bool) {
	(action.to_owned(), ok)
}

#[test]
fn every_worker_reports_on_the_channel_which_closes_once_all_are_done() {
	let local = Local::in_turn(vec![Answer::new(404, br#"{"error":"Not Found"}"#)]);
	let scratch = Scratch::new("process_every_worker");
	let script = Arc::new(Script::new(vec![exited(0, b"")]));
	let fetch_crew = fetch_crew(&local, &scratch, &script);
	let kept = path_in(&fetch_crew.fetching.recording_dir, source(3));
	fs::write(&kept, []).unwrap();
	fs::create_dir_all(&fetch_crew.playlist_dir).unwrap();
	let (tx, rx) = channel::unbounded();

	process(
		fetch_crew,
		GroupedEntry {
			fs: entry(vec![source(1)], vec![source(9)]),
			playlist: HashMap::from([(String::from("named"), entry(vec![source(3)], Vec::new()))]),
			quality: HashMap::from([(2, entry(vec![source(3)], Vec::new()))]),
		},
		Some(vec![kept]),
		None,
		tx,
	);

	assert_eq!(
		reported(&rx),
		[
			said("AddGain", true),
			said("FetchMusicBrainz", false),
			said("RemoveFile", false),
			said("SyncPlaylist", true),
			said("SyncPlaylist", true),
		]
	);
}

#[test]
fn a_submission_has_its_own_worker_rate_the_pending_values() {
	let local = Local::in_turn(vec![Answer::new(200, b"")]);
	let scratch = Scratch::new("process_submission");
	let script = Arc::new(Script::new(Vec::new()));
	let (tx, rx) = channel::unbounded();
	let pending = Pending {
		cache_root: scratch.path().to_path_buf(),
		client: client(),
		rating: vec![(source(1), 70)],
		submitted: HashMap::new(),
		wire: wire(&local),
	};

	process(
		fetch_crew(&local, &scratch, &script),
		GroupedEntry::default(),
		None,
		Some((String::from("token"), pending)),
		tx,
	);

	assert_eq!(reported(&rx), [said("SubmitRating(1)", true)]);
}
