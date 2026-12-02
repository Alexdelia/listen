use async_std::task::block_on;

use crate::args::{self, Command};
use crate::{completion, env, r#match, outlier, recommend, sync};

pub(crate) fn main() -> miette::Result<()> {
	env::read();

	let args = args::parse();

	if let Some(Command::Completion { shell }) = &args.command {
		completion::run(*shell);
		return Ok(());
	}

	if let Some(Command::Match { mbid }) = &args.command {
		block_on(r#match::run(&args.path, &mbid.to_string(), false))?;
		return Ok(());
	}

	if let Some(Command::Outlier {
		username,
		refresh,
		interactive,
		api,
	}) = &args.command
	{
		return outlier::run(
			&args.path,
			username.as_deref(),
			*refresh,
			*interactive,
			*api,
		);
	}

	if let Some(Command::Recommend {
		target,
		unlistened,
		source,
		sort,
		island,
		json,
		limit,
	}) = &args.command
	{
		return block_on(recommend::run(
			&args.path,
			recommend::Request {
				target: target.as_deref(),
				unlistened: *unlistened,
				source: *source,
				sort: *sort,
				arg: island,
				trace: json.then_some(*limit),
			},
		));
	}

	sync::run(&args.path, args.refresh_metadata)
}
