use std::sync::Arc;

use listen_clock::Clock;
use ureq::{
	Body, Error, SendBody,
	http::{Request, Response},
	middleware::MiddlewareNext,
};

use crate::hold::left;

pub(crate) fn gate(
	clock: Arc<dyn Clock>,
) -> impl Fn(Request<SendBody<'_>>, MiddlewareNext<'_>) -> Result<Response<Body>, Error>
+ Send
+ Sync
+ 'static {
	move |request, next| {
		if let Some(host) = request.uri().host() {
			wait_out(clock.as_ref(), host);
		}

		next.handle(request)
	}
}

fn wait_out(clock: &dyn Clock, host: &str) {
	while let Some(left) = left(clock, host) {
		clock.sleep(left);
	}
}
