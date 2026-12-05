use std::{fs, path::Path};

pub(in crate::outlier::dump) const OWN: u32 = 7;

pub(in crate::outlier::dump) fn known(cache: &Path, username: &str) {
	let dir = cache.join("listener");
	fs::create_dir_all(&dir).expect("the listener cache is created");
	fs::write(
		dir.join(format!("{username}.json")),
		format!("{{\"id\":{OWN}}}"),
	)
	.expect("the listener is written");
}
