use std::{collections::HashSet, fs, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::{
	declaration::{Entry, Source},
	library,
};

use super::{GroupedEntry, LibraryDir, SyncEntry, add, remove, sort};

pub(in crate::sync) struct Filtered {
	pub entry: GroupedEntry<SyncEntry>,
	pub kept: Vec<Source>,
}

pub(in crate::sync) fn sync(dir: &LibraryDir<'_>, list: Vec<Entry>) -> miette::Result<Filtered> {
	create(dir.recording)?;
	create(dir.playlist)?;

	let mut existing = existing(dir)?;
	let mut ret = GroupedEntry::<SyncEntry>::default();
	let mut kept = Vec::new();

	for entry in list {
		add::fs(&mut existing.fs, &mut ret.fs.add, &mut kept, &entry);
		add::quality(&mut existing.quality, &mut ret.quality, &entry);
		add::playlist(&mut existing.playlist, &mut ret.playlist, &entry);
	}

	ret.fs.remove.extend(existing.fs);
	remove::grouped(existing.quality, &mut ret.quality);
	remove::grouped(existing.playlist, &mut ret.playlist);

	ret.quality.retain(|_, sync| sync.changed());
	ret.playlist.retain(|_, sync| sync.changed());

	ret.fs.sort();
	sort::grouped(&mut ret.quality);
	sort::grouped(&mut ret.playlist);

	Ok(Filtered { entry: ret, kept })
}

fn create(dir: &Path) -> miette::Result<()> {
	fs::create_dir_all(dir)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", dir.display()))
}

fn existing(dir: &LibraryDir<'_>) -> miette::Result<GroupedEntry<HashSet<Source>>> {
	let m3u = library::playlist::existing_in(dir.playlist)?;

	library::recording::existing_in(dir.recording).map(|fs| GroupedEntry {
		fs,
		playlist: m3u.playlist,
		quality: m3u.quality,
	})
}
