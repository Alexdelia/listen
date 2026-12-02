use std::time::{Duration, Instant};

use crate::music_brainz::auth::held::{Held, MARGIN, fresh};

fn held_for(lasts: Duration, now: Instant) -> Held {
	Held {
		access: String::from("access"),
		until: now + lasts,
	}
}

#[test]
fn a_token_with_time_left_is_reused() {
	let now = Instant::now();

	assert!(fresh(&held_for(Duration::from_secs(3600), now), now));
}

#[test]
fn a_token_about_to_expire_is_not_reused() {
	let now = Instant::now();

	assert!(!fresh(&held_for(MARGIN, now), now));
}
