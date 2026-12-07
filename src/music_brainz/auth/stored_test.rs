use std::fs;

use crate::{
	music_brainz::auth::{
		SCOPE,
		stored::{Kept, Stored, kept, path, store, stored, superseded_path},
	},
	test_support::Scratch,
};

fn stored_for(scope: &str) -> Stored {
	Stored {
		scope: scope.to_owned(),
		refresh: String::from("refresh"),
	}
}

#[test]
fn a_token_granted_the_current_scope_is_refreshed() {
	assert!(
		matches!(kept(Some(stored_for(SCOPE)), false), Kept::Refresh(refresh) if refresh == "refresh")
	);
}

#[test]
fn a_token_granted_another_scope_is_not_reused() {
	assert!(matches!(
		kept(Some(stored_for("rating")), false),
		Kept::Outscoped
	));
}

#[test]
fn the_plain_token_written_before_scopes_were_kept_asks_for_a_new_login() {
	assert!(matches!(kept(None, true), Kept::Outscoped));
}

#[test]
fn no_token_at_all_is_nothing_to_refresh() {
	assert!(matches!(kept(None, false), Kept::Nothing));
}

#[test]
fn nothing_is_stored_under_a_cache_root_nothing_was_written_to() {
	let scratch = Scratch::new("token_nothing");

	assert!(matches!(stored(scratch.path()), Ok(Kept::Nothing)));
}

#[test]
fn a_stored_refresh_token_is_read_back_under_the_current_scope() {
	let scratch = Scratch::new("token_round_trip");

	store(scratch.path(), "R").expect("the token is stored");

	assert!(matches!(stored(scratch.path()), Ok(Kept::Refresh(refresh)) if refresh == "R"));
}

#[test]
fn storing_a_token_removes_the_plain_one_written_before_scopes_were_kept() {
	let scratch = Scratch::new("token_superseded");
	fs::write(superseded_path(scratch.path()), "old").expect("the old token is planted");

	assert!(matches!(stored(scratch.path()), Ok(Kept::Outscoped)));

	store(scratch.path(), "R").expect("the token is stored");

	assert!(!superseded_path(scratch.path()).exists());
	assert!(path(scratch.path()).exists());
}

#[test]
fn a_token_file_that_holds_no_token_is_nothing_to_refresh() {
	let scratch = Scratch::new("token_garbage");
	fs::write(path(scratch.path()), "not json").expect("the file is planted");

	assert!(matches!(stored(scratch.path()), Ok(Kept::Nothing)));
}

#[test]
fn a_token_file_that_cannot_be_read_is_an_error() {
	let scratch = Scratch::new("token_unreadable");
	fs::create_dir_all(path(scratch.path())).expect("a dir stands where the file belongs");

	assert!(stored(scratch.path()).is_err());
}

#[test]
fn a_token_cannot_be_stored_where_the_cache_root_is_a_file() {
	let scratch = Scratch::new("token_root_file");
	let root = scratch.path().join("root");
	fs::write(&root, "a file").expect("the file is planted");

	assert!(store(&root, "R").is_err());
}

#[test]
fn a_plain_token_that_cannot_be_removed_is_an_error_naming_it() {
	let scratch = Scratch::new("token_unremovable");
	fs::create_dir_all(superseded_path(scratch.path()))
		.expect("a dir stands where the file belongs");

	let error = store(scratch.path(), "R").expect_err("a dir cannot be removed as a file");

	assert!(error.to_string().starts_with("cannot remove "));
}
