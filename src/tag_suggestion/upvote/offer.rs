use std::io::Write;

use miette::IntoDiagnostic as _;

use crate::{
	declaration::Source,
	music_brainz::auth::Client,
	prompt,
	tag_suggestion::{output, select::Suggestion},
};

use super::{ballot::Ballot, vote::vote};

const ASKED: &str = "genre to upvote";

pub(in crate::tag_suggestion) fn offer(
	source: Source,
	suggestions: &[Suggestion],
	ballot: &mut Ballot<'_>,
) -> miette::Result<()> {
	let Some(client) = askable(suggestions, ballot)? else {
		return print(ballot.out, suggestions, &[]);
	};

	let checked = prompt::check(ballot.term, ASKED, &output::items(suggestions))?
		.into_iter()
		.filter_map(|index| suggestions.get(index))
		.map(|suggestion| suggestion.name.as_str())
		.collect::<Vec<_>>();

	let cast = vote(ballot, &client, source, checked);
	print(ballot.out, suggestions, &cast.upvoted)?;
	cast.outcome.say(ballot.out, ballot.err)
}

fn askable(suggestions: &[Suggestion], ballot: &mut Ballot<'_>) -> miette::Result<Option<Client>> {
	if suggestions.is_empty() || !prompt::interactive(ballot.term) {
		return Ok(None);
	}

	(ballot.credential)(ballot.err)
}

fn print(out: &mut dyn Write, suggestions: &[Suggestion], upvoted: &[&str]) -> miette::Result<()> {
	output::rows(suggestions, upvoted)
		.iter()
		.try_for_each(|row| writeln!(out, "{row}"))
		.into_diagnostic()
}
