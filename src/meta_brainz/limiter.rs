use std::{
	num::NonZeroU32,
	sync::{Arc, LazyLock},
};

use musicbrainz_rs::api_bindium::governor::{DefaultDirectRateLimiter, Quota, RateLimiter};

const PER_SECOND: NonZeroU32 = NonZeroU32::MIN;

static SHARED: LazyLock<Limiter> =
	LazyLock::new(|| Arc::new(RateLimiter::direct(Quota::per_second(PER_SECOND))));

pub(crate) type Limiter = Arc<DefaultDirectRateLimiter>;

pub(crate) fn limiter() -> Limiter {
	Arc::clone(&SHARED)
}
