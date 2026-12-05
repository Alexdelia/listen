use async_std::task::block_on;

use crate::args::{self, Args, Command};
use crate::world::{self, World};
use crate::{completion, env, r#match, outlier, recommend, sync, tag_suggestion};

pub(crate) fn main() -> miette::Result<()> {
	env::read();

	start(args::parse(), &mut world::real())
}

pub(crate) fn start(args: Args, world: &mut World) -> miette::Result<()> {
	match args.command {
		Some(Command::ShellCompletion { shell }) => completion::run(shell, &mut world.out),
		Some(Command::Match { mbid }) => block_on(r#match::run(
			world,
			&args.path,
			&mbid.to_string(),
			&tag_suggestion::suggest,
		))
		.map(drop),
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
