use std::{fs, path::Path};

pub(crate) fn archived(root: &Path, archive: &str, inside: &str, file_list: &[(&str, &str)]) {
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

pub(crate) fn packed(root: &Path, archive: &str, inside: &str, dir: &Path) {
	let mut builder = tar::Builder::new(fs::File::create(root.join(archive)).unwrap());
	builder.append_dir_all(inside, dir).unwrap();
	builder.finish().unwrap();
}

pub(crate) fn checksummed(root: &Path, archive: &str) {
	fs::write(
		root.join(format!("{archive}.sha256")),
		"0123  archive.tar\n",
	)
	.unwrap();
}
