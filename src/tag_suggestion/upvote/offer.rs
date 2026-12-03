use console::Term;

use crate::{
	declaration::Source,
	music_brainz::auth::{self, Client},
	prompt,
	tag_suggestion::{output, select::Suggestion},
};

use super::vote::vote;

const ASKED: &str = "genre to upvote";

pub(in crate::tag_suggestion) fn offer(
	source: Source,
	suggestions: &[Suggestion],
) -> miette::Result<()> {
	let Some(client) = askable(suggestions) else {
		print(suggestions, &[]);
		return Ok(());
	};

	let checked = prompt::check(&Term::stderr(), ASKED, &output::items(suggestions))?
		.into_iter()
		.filter_map(|checked| suggestions.get(checked))
		.map(|suggestion| suggestion.name.as_str())
		.collect::<Vec<_>>();

	let vote = vote(&client, source, checked);
	print(suggestions, vote.upvoted());
	vote.say();

	Ok(())
}

fn askable(suggestions: &[Suggestion]) -> Option<Client> {
	if suggestions.is_empty() || !prompt::interactive(&Term::stderr()) {
		return None;
	}

	auth::client()
}

fn print(suggestions: &[Suggestion], upvoted: &[&str]) {
	for row in output::rows(suggestions, upvoted) {
		println!("{row}");
	}
}
