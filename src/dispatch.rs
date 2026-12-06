use std::path::Path;

use async_std::task::block_on;

use crate::args::{self, Args, Command};
use crate::env::Var;
use crate::meta_brainz::limiter;
use crate::tag_suggestion::Suggester;
use crate::world::{self, World};
use crate::{completion, env, r#match, outlier, recommend, sync};

pub(crate) fn main() -> miette::Result<()> {
	env::read();

	start(args::parse(), &mut world::real())
}

pub(crate) fn start(args: Args, world: &mut World) -> miette::Result<()> {
	match args.command {
		Some(Command::ShellCompletion { shell }) => completion::run(shell, &mut world.out),
		Some(Command::Match { mbid }) => matched(world, &args.path, &mbid.to_string()),
		Some(Command::Outlier {
			username,
			refresh,
			interactive,
			api,
		}) => outlier::run(
			world,
			&args.path,
			username.as_deref(),
			refresh,
			interactive,
			api,
		),
		Some(Command::Recommend {
			target,
			unlistened,
			source,
			sort,
			island,
			json,
			limit,
		}) => recommend::run(
			world,
			&args.path,
			recommend::Request {
				target: target.as_deref(),
				unlistened,
				source,
				sort,
				arg: &island,
				trace: json.then_some(limit),
			},
		),
		None => sync::run(world, &args.path, args.refresh_metadata),
	}
}

fn matched(world: &mut World, path: &Path, mbid: &str) -> miette::Result<()> {
	let suggester = Suggester::wired(world, &limiter(), env::enabled(Var::ComputeTagSuggestion));

	block_on(r#match::run(world, path, mbid, &suggester)).map(drop)
}
