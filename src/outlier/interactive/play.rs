use std::path::{Path, PathBuf};

use listen_process::{Call, Run};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use crate::{declaration::Source, library::recording};

const PLAYER: &str = "mpc";

pub(super) struct Player<'player> {
	recording: &'player Path,
	root: Option<PathBuf>,
	run: &'player dyn Run,
}

impl<'player> Player<'player> {
	fn indexed_root(&self, path: &Path) -> Option<(PathBuf, String)> {
		path.ancestors()
			.skip(1)
			.filter_map(|root| {
				relative(root, path)
					.ok()
					.map(|uri| (root.to_path_buf(), uri))
			})
			.find(|candidate| indexed(self.run, &candidate.1))
	}

	pub(super) const fn new(run: &'player dyn Run, recording: &'player Path) -> Self {
		Self {
			recording,
			root: None,
			run,
		}
	}

	pub(super) fn play(&mut self, mbid: Source) -> miette::Result<()> {
		let uri = self.uri(mbid)?;

		mpc(self.run, &["insert", &uri])?;
		mpc(self.run, &["next"])?;
		mpc(self.run, &["play"])
	}

	fn uri(&mut self, mbid: Source) -> miette::Result<String> {
		let declared = recording::path_in(self.recording, mbid);
		let path = declared
			.canonicalize()
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot resolve {}", declared.display()))?;

		if let Some(known) = self.root.as_ref() {
			return relative(known, &path);
		}

		let (root, uri) = self
			.indexed_root(&path)
			.ok_or_else(|| miette!("{PLAYER} does not index {mbid}"))?;
		self.root = Some(root);

		Ok(uri)
	}
}

fn relative(root: &Path, path: &Path) -> miette::Result<String> {
	Ok(path
		.strip_prefix(root)
		.into_diagnostic()
		.wrap_err_with(|| format!("{} not under {}", path.display(), root.display()))?
		.to_string_lossy()
		.into_owned())
}

fn indexed(run: &dyn Run, uri: &str) -> bool {
	run.output(&Call::new(PLAYER).argument("listall").argument(uri))
		.is_ok_and(|output| output.status.success())
}

fn mpc(run: &dyn Run, argument: &[&str]) -> miette::Result<()> {
	let output = run
		.output(&Call::new(PLAYER).argument_list(argument.iter().copied()))
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {PLAYER}"))?;

	if !output.status.success() {
		return Err(miette!(
			"{PLAYER} {argument}\n{err}",
			argument = argument.join(" "),
			err = String::from_utf8_lossy(&output.stderr)
		));
	}

	Ok(())
}
