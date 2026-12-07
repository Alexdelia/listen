use std::{
	fs::{self, File},
	io,
	path::{Path, PathBuf},
};

use console::Term;
use indicatif::ProgressBar;
use miette::{IntoDiagnostic as _, WrapErr as _, miette};
use ureq::Agent;

use crate::{bar, draw_target::draw_target, endpoint::Endpoint};

const DIR: &str = "weights";
const REPOSITORY: &str = "mtg-upf/discogs-maest-30s-pw-129e-519l/resolve";
const REVISION: &str = "6c35f32a350f74351870937d5ae0bae1d898d1df";
const PARTIAL: &str = "partial";

pub(super) const FILE: [(&str, u64); 4] = [
	("config.json", 36_729),
	("preprocessor_config.json", 476),
	("feature_extraction_maest.py", 10_162),
	("model.safetensors", 347_827_260),
];

pub(super) fn ensure(
	model: &Path,
	agent: &Agent,
	endpoint: &Endpoint,
	bar: &Term,
) -> miette::Result<PathBuf> {
	let dir = model.join(DIR);

	for (name, size) in FILE {
		let path = dir.join(name);
		if !present(&path, size) {
			fetch(agent, bar, &url(endpoint, name), &path, size)?;
		}
	}

	Ok(dir)
}

pub(super) fn present(path: &Path, size: u64) -> bool {
	fs::metadata(path).is_ok_and(|metadata| metadata.len() == size)
}

pub(super) fn url(endpoint: &Endpoint, name: &str) -> String {
	format!(
		"{hub}/{REPOSITORY}/{REVISION}/{name}",
		hub = endpoint.hugging_face
	)
}

pub(super) fn fetch(
	agent: &Agent,
	bar: &Term,
	url: &str,
	path: &Path,
	size: u64,
) -> miette::Result<()> {
	let partial = path.with_extension(PARTIAL);
	listen_cache::prepare(&partial)?;

	let body = agent
		.get(url)
		.call()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to fetch {url}"))?
		.into_body()
		.into_reader();

	let written = bar::byte_template("weights", "cyan").and_then(|style| {
		let progress =
			ProgressBar::with_draw_target(Some(size), draw_target(bar)).with_style(style);
		let copied = copied_into(&mut progress.wrap_read(body), &partial, url);
		progress.finish_and_clear();

		copied
	})?;

	if written != size {
		drop(fs::remove_file(&partial));
		return Err(miette!(
			help = format!(
				"the model at {url} changed, update FILE in {file}",
				file = file!()
			),
			"{name} is {written} bytes, expected {size}",
			name = path.file_name().unwrap_or_default().display()
		));
	}

	fs::rename(&partial, path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot move into {}", path.display()))
}

fn copied_into(body: &mut impl io::Read, partial: &Path, url: &str) -> miette::Result<u64> {
	let mut file = File::create(partial)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", partial.display()))?;

	io::copy(body, &mut file)
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to download {url}"))
}
