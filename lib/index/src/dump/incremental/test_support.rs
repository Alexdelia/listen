use std::{fs, path::Path};

use super::{
	super::{listen, rsync},
	pending::{Pending, pending_of},
	url::{ARCHIVE, EXT, SUFFIX},
};

pub(in crate::dump) const MEBI: u64 = 1 << 20;
pub(in crate::dump) const THREE_MEBI: u64 = 3 << 20;
pub(in crate::dump) const TWO_MEBI: u64 = 1 << 21;

pub(in crate::dump) fn entry(name: &str, size: u64) -> rsync::Entry {
	rsync::Entry {
		name: name.to_owned(),
		size,
	}
}

pub(in crate::dump) fn stamped_entry(stem: &str, size: u64) -> rsync::Entry {
	entry(
		&format!(
			"{prefix}{stem}{SUFFIX}/{ARCHIVE}{stem}{SUFFIX}{EXT}",
			prefix = listen::PREFIX
		),
		size,
	)
}

pub(in crate::dump) fn pending(stem: &str, size: u64) -> Pending {
	pending_of(&stamped_entry(stem, size)).expect("a stamped entry is pending")
}

pub(in crate::dump) fn archive_of(stem: &str) -> String {
	format!("{ARCHIVE}{stem}{SUFFIX}{EXT}")
}

pub(in crate::dump) fn archived(
	root: &Path,
	archive: &str,
	inside: &str,
	file_list: &[(&str, &str)],
) {
	let mut builder = tar::Builder::new(fs::File::create(root.join(archive)).unwrap());

	for &(name, content) in file_list {
		let mut header = tar::Header::new_gnu();
		header.set_size(u64::try_from(content.len()).unwrap());
		header.set_mode(0o644);
		header.set_cksum();
		builder
			.append_data(&mut header, format!("{inside}/{name}"), content.as_bytes())
			.unwrap();
	}

	builder.finish().unwrap();
}
