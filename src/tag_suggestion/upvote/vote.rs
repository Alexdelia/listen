use crate::{
	declaration::Source,
	music_brainz::auth::{self, Client},
};

use super::{ballot::Ballot, outcome::Outcome, submit};

pub(super) struct Vote<'checked> {
	pub outcome: Outcome,
	pub upvoted: Vec<&'checked str>,
}

pub(super) fn vote<'checked>(
	ballot: &mut Ballot<'_>,
	client: &Client,
	source: Source,
	checked: Vec<&'checked str>,
) -> Vote<'checked> {
	if checked.is_empty() {
		return Vote {
			outcome: Outcome::Silent,
			upvoted: checked,
		};
	}

	let submitted = auth::acquire(
		&ballot.remote,
		client,
		ballot.cache_root,
		ballot.out,
		ballot.err,
		ballot.term,
		ballot.run,
	)
	.and_then(|bearer| {
		bearer
			.map(|token| submit::submit(&ballot.remote, &token, source, &checked))
			.transpose()
	});

	match submitted {
		Ok(Some(())) => Vote {
			outcome: Outcome::Silent,
			upvoted: checked,
		},
		Ok(None) => Vote {
			outcome: Outcome::NoLogin,
			upvoted: Vec::new(),
		},
		Err(failure) => Vote {
			outcome: Outcome::Failed(failure),
			upvoted: Vec::new(),
		},
	}
}
