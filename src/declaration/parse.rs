use std::{collections::HashSet, fs, path::Path};

use miette::{Diagnostic, IntoDiagnostic, NamedSource, SourceSpan, WrapErr};

use super::Entry;

#[derive(Debug, thiserror::Error, Diagnostic)]
#[error("{reason}")]
pub(super) struct Malformed {
	reason: String,
	#[source_code]
	declaration: NamedSource<String>,
	#[label("{note}")]
	pub(super) at: SourceSpan,
	note: &'static str,
}

pub(crate) fn parse<P>(path: P) -> miette::Result<Vec<Entry>>
where
	P: AsRef<Path>,
{
	let path = path.as_ref();

	let content = fs::read_to_string(path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))?;

	match ron::from_str::<Vec<Entry>>(&content) {
		Ok(list) => {
			duplicate(&list, &content, path)?;
			Ok(list)
		}
		Err(e) => {
			let at = offset(&content, e.span.start.line, e.span.start.col);

			Err(Malformed {
				reason: e.code.to_string(),
				declaration: named(path, content),
				at: (at, 1).into(),
				note: "here",
			})?
		}
	}
}

fn offset(content: &str, line: usize, col: usize) -> usize {
	let before: usize = content
		.split_inclusive('\n')
		.take(line.saturating_sub(1))
		.map(str::len)
		.sum();
	let within = content[before..]
		.char_indices()
		.nth(col.saturating_sub(1))
		.map_or(0, |(at, _)| at);

	before + within
}

fn named(path: &Path, content: String) -> NamedSource<String> {
	NamedSource::new(path.to_string_lossy(), content)
}

fn duplicate(list: &[Entry], content: &str, path: &Path) -> miette::Result<()> {
	let mut seen = HashSet::with_capacity(list.len());

	let Some(entry) = list.iter().find(|entry| !seen.insert(entry.s)) else {
		return Ok(());
	};

	let mbid = entry.s.to_string();
	let at = content
		.split_inclusive('\n')
		.scan(0, |start, line| {
			let at = *start;
			*start += line.len();
			Some((at, line))
		})
		.filter(|(_, line)| !line.trim_start().starts_with("//"))
		.filter_map(|(start, line)| {
			line.to_ascii_lowercase()
				.find(&mbid)
				.map(|within| start + within)
		})
		.nth(1)
		.unwrap_or_default();

	Err(Malformed {
		reason: format!("duplicate source {mbid}"),
		declaration: named(path, content.to_owned()),
		at: (at, mbid.len()).into(),
		note: "declared again here",
	})?
}
