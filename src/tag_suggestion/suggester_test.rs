use std::ptr;

use listen_process::Call;

use crate::{
	env::{self, Var},
	meta_brainz::test_support::permissive,
	music_brainz::auth,
	tag_suggestion::{Suggester, upvote::Credential},
	world::test_support::in_memory,
};

#[test]
fn a_wired_suggester_takes_the_world_parts_and_the_gate_given() {
	let (world, _heard) = in_memory();

	let suggester = Suggester::wired(&world, &permissive(), true);

	assert!(suggester.enabled);
	assert_eq!(
		suggester.endpoint.musicbrainz_web,
		world.endpoint.musicbrainz_web
	);
	assert!(!suggester.term.is_term());
	assert!(!suggester.bar.is_term());
	assert_eq!(suggester.clock.system(), world.clock.system());
}

#[test]
fn a_wired_suggester_runs_through_the_world_runner() {
	let (world, _heard) = in_memory();

	let suggester = Suggester::wired(&world, &permissive(), true);

	assert_eq!(
		suggester
			.run
			.status(&Call::new("maest"))
			.unwrap_err()
			.to_string(),
		"no reply left for maest"
	);
}

#[test]
fn a_wired_suggester_reads_the_real_cache_root_credentials_and_client_id() {
	let (world, _heard) = in_memory();

	let suggester = Suggester::wired(&world, &permissive(), true);

	assert_eq!((suggester.cache)().ok(), listen_cache::root().ok());
	let real_credential: Credential = auth::client;
	let real_env: fn(Var) -> miette::Result<String> = env::get;

	assert!(ptr::fn_addr_eq(suggester.credential, real_credential));
	assert!(ptr::fn_addr_eq(suggester.env, real_env));
}

#[test]
fn a_suggester_wired_off_stays_off() {
	let (world, _heard) = in_memory();

	assert!(!Suggester::wired(&world, &permissive(), false).enabled);
}
