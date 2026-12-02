use async_std::{channel::Sender, task::block_on};

use super::{
	channel::{self, Action, Status},
	rate,
};

pub(super) enum Rating {
	Submit(String, rate::Pending),
	Failed(usize),
	Skip,
}

impl Rating {
	pub(super) const fn count(&self) -> usize {
		match self {
			Self::Submit(_, pending) => pending.rating.len(),
			Self::Failed(count) => *count,
			Self::Skip => 0,
		}
	}

	pub(super) fn submit(self) -> Option<(String, rate::Pending)> {
		match self {
			Self::Submit(bearer, pending) => Some((bearer, pending)),
			_ => None,
		}
	}
}

pub(super) fn acquire_rating(pending: Option<rate::Pending>, tx: &Sender<Status>) -> Rating {
	let Some(pending) = pending else {
		return Rating::Skip;
	};

	if pending.rating.is_empty() {
		return Rating::Skip;
	}

	match rate::acquire(&pending) {
		Ok(Some(bearer)) => Rating::Submit(bearer, pending),
		Ok(None) => Rating::Skip,
		Err(e) => {
			block_on(channel::report(tx, Action::SubmitRating(0), Err(e)));
			Rating::Failed(pending.rating.len())
		}
	}
}
