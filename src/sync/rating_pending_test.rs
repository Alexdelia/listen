use std::{io::Write, sync::Arc};

use listen_process::test_support::Script;
use miette::miette;

use crate::{
	declaration::Entry,
	endpoint::test_support::Local,
	meta_brainz::test_support::permissive,
	sync::{
		rating_pending::rating_pending,
		test_support::{Ground, client, source, wired, world_on},
	},
};

#[test]
fn a_found_credential_leaves_every_declared_rating_pending_against_the_world_endpoint() {
	let local = Local::in_turn(Vec::new());
	let ground = Ground::new("pending_found");
	let (mut world, heard) = world_on(&local, Arc::new(Script::new(Vec::new())));
	let mut wiring = wired(true);
	wiring.credential = |_err: &mut dyn Write| Ok(Some(client()));
	let declared = Entry {
		source: source(1),
		quality: 2,
		playlist: Vec::new(),
	};

	let pending = rating_pending(
		&mut world,
		&ground.place(),
		&wiring,
		&permissive(),
		&[declared],
	)
	.unwrap()
	.unwrap();

	assert_eq!(pending.rating.len(), 1);
	assert_eq!(pending.cache_root, ground.cache());
	assert_eq!(
		pending.wire.endpoint.musicbrainz_web,
		local.endpoint.musicbrainz_web
	);
	assert_eq!(heard.err.text(), "");
}

#[test]
fn a_credential_that_cannot_be_read_stops_the_rating() {
	let local = Local::in_turn(Vec::new());
	let ground = Ground::new("pending_unreadable");
	let (mut world, _heard) = world_on(&local, Arc::new(Script::new(Vec::new())));
	let mut wiring = wired(true);
	wiring.credential = |_err: &mut dyn Write| Err(miette!("unreadable credential"));

	let error = rating_pending(&mut world, &ground.place(), &wiring, &permissive(), &[])
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "unreadable credential");
}
