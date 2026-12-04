use std::io::Write;

use chrono::NaiveDate;
use console::style;
use miette::{IntoDiagnostic as _, miette};

use crate::{args::RecommendSource, endpoint::Remote};

use super::{
	super::{
		feed::{self, Fed},
		queue::Queue,
		selection,
	},
	choose::choose,
	exploration::explorations,
	fetch,
	track::tracks,
};

pub(in crate::recommend) fn feed(
	username: &str,
	source: RecommendSource,
	remote: &Remote<'_>,
	err: &mut dyn Write,
) -> miette::Result<Option<Fed>> {
	if !selection::weekly(source) {
		return Ok(None);
	}

	let listed = fetch::created_for(remote, username).and_then(|body| explorations(&body));
	let Some(found) = tolerated(source, listed, err)? else {
		return Ok(None);
	};

	let chosen = choose(&found, source);
	if chosen.is_empty() {
		return missing(username, source, err);
	}

	let week: Vec<NaiveDate> = chosen.iter().map(|exploration| exploration.week).collect();

	let mut recommendation = Vec::new();
	for exploration in chosen {
		let read = fetch::playlist(remote, exploration.mbid)
			.and_then(|body| tracks(&body, exploration.week));

		if let Some(track) = tolerated(source, read, err)? {
			recommendation.extend(track);
		}
	}

	Ok(Some(Fed {
		feed: Box::new(Queue::new(recommendation)),
		report: feed::Report::WeeklyExploration {
			username: username.to_owned(),
			week,
		},
	}))
}

fn tolerated<T>(
	source: RecommendSource,
	fetched: miette::Result<T>,
	err: &mut dyn Write,
) -> miette::Result<Option<T>> {
	match fetched {
		Ok(value) => Ok(Some(value)),
		Err(failure) if selection::tolerates_missing_weekly(source) => {
			let shown = format!("{failure:?}");
			writeln!(err, "{shown}").into_diagnostic()?;

			Ok(None)
		}
		Err(failure) => Err(failure),
	}
}

fn missing(
	username: &str,
	source: RecommendSource,
	err: &mut dyn Write,
) -> miette::Result<Option<Fed>> {
	if selection::tolerates_missing_weekly(source) {
		writeln!(
			err,
			"{}{}",
			style("no weekly-exploration playlist for ").yellow(),
			style(&username).bold().yellow()
		)
		.into_diagnostic()?;

		return Ok(None);
	}

	Err(miette!(
		help = "listenbrainz keeps the two most recent, generated every monday",
		"no weekly-exploration playlist for {username}"
	))
}
