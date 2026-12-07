use std::{collections::HashSet, fs, path::Path};

use miette::{Diagnostic, IntoDiagnostic as _, NamedSource, SourceSpan, WrapErr as _};

use super::Entry;

#[derive(Debug, thiserror::Error, Diagnostic)]
#[error("{reason}")]
struct Malformed {
	#[label("{note}")]
	at: SourceSpan,
	#[source_code]
	declaration: NamedSource<String>,
	note: &'static str,
	reason: String,
}

pub(crate) fn parse(path: &Path) -> miette::Result<Vec<Entry>> {
	let content = fs::read_to_string(path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))?;

	match ron::from_str::<Vec<Entry>>(&content) {
		Ok(list) => {
			duplicate(&list, &content, path)?;
			Ok(list)
		}
		Err(error) => {
			let at = offset(&content, error.span.start.line, error.span.start.col);

			Err(Malformed {
				at: (at, 1).into(),
				declaration: named(path, content),
				note: "here",
				reason: error.code.to_string(),
			}
			.into())
		}
	}
}

fn offset(content: &str, line: usize, col: usize) -> usize {
	let before: usize = content
		.split_inclusive('\n')
		.take(line.saturating_sub(1))
		.map(str::len)
		.sum();
	let within = content
		.get(before..)
		.unwrap_or_default()
		.char_indices()
		.nth(col.saturating_sub(1))
		.map_or(0, |(at, _)| at);

	before.saturating_add(within)
}

fn named(path: &Path, content: String) -> NamedSource<String> {
	NamedSource::new(path.to_string_lossy(), content)
}

fn duplicate(list: &[Entry], content: &str, path: &Path) -> miette::Result<()> {
	let mut seen = HashSet::with_capacity(list.len());

	let Some(entry) = list.iter().find(|entry| !seen.insert(entry.source)) else {
		return Ok(());
	};

	let mbid = entry.source.to_string();
	let at = content
		.split_inclusive('\n')
		.scan(0, |start: &mut usize, line| {
			let at = *start;
			*start = at.saturating_add(line.len());
			Some((at, line))
		})
		.filter(|&(_, line)| !line.trim_start().starts_with("//"))
		.filter_map(|(start, line)| {
			line.to_ascii_lowercase()
				.find(&mbid)
				.map(|within| start.saturating_add(within))
		})
		.nth(1)
		.unwrap_or_default();

	Err(Malformed {
		at: (at, mbid.len()).into(),
		declaration: named(path, content.to_owned()),
		note: "declared again here",
		reason: format!("duplicate source {mbid}"),
	}
	.into())
}
