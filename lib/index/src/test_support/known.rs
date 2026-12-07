use std::{fs, path::Path};

pub(crate) fn known(cache: &Path, name: &str, id: u32) {
	let dir = cache.join("listener");
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join(format!("{name}.json")), format!("{{\"id\":{id}}}")).unwrap();
}
