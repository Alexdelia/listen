use console::{Term, style};

use crate::{
	declaration::Source,
	endpoint::{Endpoint, Remote},
	meta_brainz::limiter,
	music_brainz::auth::{self, Client},
};

use super::submit;

pub(super) enum Vote<'a> {
	Upvoted(Vec<&'a str>),
	Unchecked,
	NoLogin,
	Failed(miette::Report),
}

impl Vote<'_> {
	pub(super) fn upvoted(&self) -> &[&str] {
		match self {
			Self::Upvoted(upvoted) => upvoted,
			Self::Unchecked | Self::NoLogin | Self::Failed(_) => &[],
		}
	}

	pub(super) fn say(&self) {
		match self {
			Self::Upvoted(_) | Self::Unchecked => {}
			Self::NoLogin => println!(
				"{}",
				style("upvote not submitted, no musicbrainz login").dim()
			),
			Self::Failed(e) => eprintln!("{}\n{e:?}", style("upvote not submitted").yellow()),
		}
	}
}

pub(super) fn vote<'a>(client: &Client, source: Source, checked: Vec<&'a str>) -> Vote<'a> {
	if checked.is_empty() {
		return Vote::Unchecked;
	}

	let submitted = crate::cache::root()
		.and_then(|root| {
			auth::acquire(
				&Remote {
					agent: listen_agent::status_kept(),
					clock: &listen_clock::Wall,
					endpoint: &Endpoint::real(),
					limiter: &limiter(),
				},
				client,
				&root,
				&mut listen_terminal::Screen,
				&mut listen_terminal::Complaint,
				&Term::stderr(),
				&listen_process::System,
			)
		})
		.and_then(|bearer| {
			bearer
				.map(|bearer| submit::submit(&bearer, source, &checked))
				.transpose()
		});

	match submitted {
		Ok(Some(())) => Vote::Upvoted(checked),
		Ok(None) => Vote::NoLogin,
		Err(e) => Vote::Failed(e),
	}
}
