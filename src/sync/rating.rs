use async_std::{channel::Sender, task::block_on};

use super::{
	channel::{self, Action, Status},
	rate,
};

const SKIPPED: Rating = Rating {
	count: 0,
	submission: None,
};

pub(super) struct Rating {
	pub count: usize,
	pub submission: Option<(String, rate::Pending)>,
}

pub(super) fn acquire_rating(
	pending: Option<rate::Pending>,
	login: &mut rate::Login<'_>,
	tx: &Sender<Status>,
) -> Rating {
	let Some(waiting) = pending.filter(|found| !found.rating.is_empty()) else {
		return SKIPPED;
	};

	match rate::acquire(&waiting, login) {
		Ok(Some(bearer)) => Rating {
			count: waiting.rating.len(),
			submission: Some((bearer, waiting)),
		},
		Ok(None) => SKIPPED,
		Err(error) => {
			block_on(channel::report(tx, Action::SubmitRating(0), Err(error)));
			Rating {
				count: waiting.rating.len(),
				submission: None,
			}
		}
	}
}
