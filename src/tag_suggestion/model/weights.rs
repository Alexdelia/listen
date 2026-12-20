use std::{
	fs::{self, File},
	io::{self, Read},
	path::{Path, PathBuf},
};

use indicatif::ProgressBar;
use listen_process::Halt;
use miette::{IntoDiagnostic as _, WrapErr as _, miette};
use ureq::Agent;

use crate::{bar, endpoint::Endpoint, tag_suggestion::screen::Screen};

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

struct Halted<'halt, R> {
	halt: &'halt Halt,
	inner: R,
}

impl<R: Read> Read for Halted<'_, R> {
	fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
		if self.halt.is_halted() {
			return Err(io::Error::other("halted"));
		}

		self.inner.read(buf)
	}
}

pub(super) fn ensure(
	model: &Path,
	agent: &Agent,
	endpoint: &Endpoint,
	screen: &Screen,
	halt: &Halt,
) -> miette::Result<PathBuf> {
	let dir = model.join(DIR);

	for (name, size) in FILE {
		let path = dir.join(name);
		if !present(&path, size) {
			fetch(agent, screen, halt, &url(endpoint, name), &path, size)?;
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
	screen: &Screen,
	halt: &Halt,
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

	let written = screen
		.bar(|target| {
			bar::byte_template("weights", "cyan")
				.map(|style| ProgressBar::with_draw_target(Some(size), target).with_style(style))
		})
		.and_then(|progress| {
			let copied = copied_into(
				&mut progress.wrap_read(Halted { halt, inner: body }),
				&partial,
				url,
			);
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

fn copied_into(body: &mut impl Read, partial: &Path, url: &str) -> miette::Result<u64> {
	let mut file = File::create(partial)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", partial.display()))?;

	io::copy(body, &mut file)
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to download {url}"))
}
