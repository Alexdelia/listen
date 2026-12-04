use std::{num::NonZeroU32, sync::Arc};

use musicbrainz_rs::api_bindium::governor::{Quota, RateLimiter};

use crate::meta_brainz::Limiter;

const PER_SECOND: NonZeroU32 = NonZeroU32::new(1_000_000).expect("a million is not zero");

pub(crate) fn permissive() -> Limiter {
	Arc::new(RateLimiter::direct(Quota::per_second(PER_SECOND)))
}
