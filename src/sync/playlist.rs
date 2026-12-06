use std::{
	collections::{HashMap, HashSet},
	fs,
	path::Path,
};

use async_std::channel::Sender;
use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::{
	declaration::{Quality, Source},
	library::{
		self,
		playlist::{parse_content, path_in, q_path_in},
		tag::Sort,
	},
};

use super::{
	channel::{Action, Status, report},
	filter::{LibraryDir, SyncEntry},
};

struct SortName<'dir> {
	name: HashMap<Source, Sort>,
	recording_dir: &'dir Path,
	unread: Vec<miette::Report>,
}

impl SortName<'_> {
	fn of(&mut self, source: Source) -> Sort {
		if let Some(sort) = self.name.get(&source) {
			return sort.clone();
		}

		let sort = library::tag::sort_in(self.recording_dir, source).unwrap_or_else(|error| {
			self.unread.push(error);
			library::tag::unnamed()
		});
		drop(self.name.insert(source, sort.clone()));

		sort
	}
}

pub(super) async fn all(
	dir: &LibraryDir<'_>,
	quality: HashMap<Quality, SyncEntry>,
	named: HashMap<String, SyncEntry>,
	tx: Sender<Status>,
) {
	let mut sort_name = SortName {
		name: HashMap::new(),
		recording_dir: dir.recording,
		unread: Vec::new(),
	};

	let mut quality_list = Vec::from_iter(quality);
	quality_list.sort_unstable_by_key(|pair| pair.0);
	for (level, sync_entry) in quality_list {
		synced(
			&q_path_in(dir.playlist, level),
			sync_entry,
			&mut sort_name,
			&tx,
		)
		.await;
	}

	let mut named_list = Vec::from_iter(named);
	named_list.sort_unstable_by(|left, right| left.0.cmp(&right.0));
	for (name, sync_entry) in named_list {
		synced(
			&path_in(dir.playlist, &name),
			sync_entry,
			&mut sort_name,
			&tx,
		)
		.await;
	}
}

async fn synced(
	path: &Path,
	sync_entry: SyncEntry,
	sort_name: &mut SortName<'_>,
	tx: &Sender<Status>,
) {
	let status = sync(path, sync_entry, sort_name);

	for unread in sort_name.unread.drain(..) {
		report(tx, Action::ReadTag, Err(unread)).await;
	}

	report(tx, Action::SyncPlaylist, status).await;
}

fn sync(path: &Path, sync: SyncEntry, sort_name: &mut SortName<'_>) -> miette::Result<()> {
	let previous = previous(path)?;

	let mut set = parse_content(&previous);
	set.extend(sync.add);
	for entry in &sync.remove {
		let _: bool = set.remove(entry);
	}

	if set.is_empty() {
		return removed(path);
	}

	let content = content(&library::playlist::header(&previous), set, sort_name)?;

	if content == previous {
		return Ok(());
	}

	fs::write(path, content)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot write {}", path.display()))
}

fn previous(path: &Path) -> miette::Result<String> {
	if !path.exists() {
		return Ok(String::new());
	}

	fs::read_to_string(path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))
}

fn removed(path: &Path) -> miette::Result<()> {
	if !path.exists() {
		return Ok(());
	}

	fs::remove_file(path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot remove {}", path.display()))
}

fn content(
	header: &str,
	set: HashSet<Source>,
	sort_name: &mut SortName<'_>,
) -> miette::Result<String> {
	let recording_dir = sort_name
		.recording_dir
		.canonicalize()
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot resolve {}", sort_name.recording_dir.display()))?;

	let mut list = set
		.into_iter()
		.map(|source| (sort_name.of(source), source))
		.collect::<Vec<_>>();
	list.sort();

	let body = list
		.into_iter()
		.map(|(_, entry)| {
			library::recording::path_in(&recording_dir, entry)
				.to_string_lossy()
				.into_owned()
		})
		.collect::<Vec<_>>()
		.join("\n");

	Ok(if header.is_empty() {
		body
	} else {
		format!("{header}\n{body}")
	})
}
