use async_std::channel::Sender;

use crate::{
	meta_brainz,
	sync::channel::{Action, Status, report},
};

use super::{Pending, cache, submit};

pub(in crate::sync) async fn sync(bearer: String, pending: Pending, tx: Sender<Status>) {
	let Pending {
		mut submitted,
		rating,
		..
	} = pending;

	for chunk in rating.chunks(submit::CHUNK) {
		let sent = submit::submit(&bearer, chunk).and_then(|()| {
			submitted.extend(chunk.iter().copied());
			cache::write(&submitted)
		});

		let gave_up = sent.as_ref().err().is_some_and(meta_brainz::gave_up);

		report(&tx, Action::SubmitRating(chunk.len()), sent).await;

		if gave_up {
			return;
		}
	}
}
