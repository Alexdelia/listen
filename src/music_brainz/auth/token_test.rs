use crate::music_brainz::auth::{
	SCOPE,
	token::{Kept, Stored, kept},
};

fn stored(scope: &str) -> Stored {
	Stored {
		scope: scope.to_owned(),
		refresh: String::from("refresh"),
	}
}

#[test]
fn a_token_granted_the_current_scope_is_refreshed() {
	assert!(
		matches!(kept(Some(stored(SCOPE)), false), Kept::Refresh(refresh) if refresh == "refresh")
	);
}

#[test]
fn a_token_granted_another_scope_is_not_reused() {
	assert!(matches!(
		kept(Some(stored("rating")), false),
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
