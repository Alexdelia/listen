use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::test_support::scratch;

use super::{
	assemble::pulled,
	part::{Part, of},
};

fn written(dir: &Path, body_list: &[&[u8]]) -> (PathBuf, Vec<Part>) {
	let archive = dir.join("a.tar");
	let span_list = body_list
		.iter()
		.scan(0_u64, |start, body| {
			let span = *start..start.saturating_add(u64::try_from(body.len()).unwrap());

			*start = span.end;

			Some(span)
		})
		.collect::<Vec<_>>();
	let part_list = of(&archive, &span_list);

	for (part, body) in part_list.iter().zip(body_list) {
		fs::write(&part.path, body).unwrap();
	}

	(archive, part_list)
}

#[test]
fn parts_are_joined_in_order_and_removed() {
	let dir = scratch::of("transfer_assemble", "order");
	let (archive, part_list) = written(&dir, &[b"012", b"3456", b"7"]);

	pulled(&archive, &part_list, 8).unwrap();

	assert_eq!(fs::read(&archive).unwrap(), b"01234567");
	assert!(part_list.iter().all(|part| !part.path.exists()));
	assert!(!dir.join("a.tar.assembling").exists());
}

#[test]
fn an_archive_already_there_is_replaced() {
	let dir = scratch::of("transfer_assemble", "replace");
	let (archive, part_list) = written(&dir, &[b"new"]);
	fs::write(&archive, b"old").unwrap();

	pulled(&archive, &part_list, 3).unwrap();

	assert_eq!(fs::read(&archive).unwrap(), b"new");
}

#[test]
fn a_part_that_cannot_be_read_stops_the_join() {
	let dir = scratch::of("transfer_assemble", "missing");
	let (archive, part_list) = written(&dir, &[b"0123"]);
	fs::remove_file(&part_list[0].path).unwrap();

	assert!(pulled(&archive, &part_list, 4).is_err());
	assert!(!archive.exists());
}

#[test]
fn parts_that_do_not_add_up_to_the_listed_size_are_kept() {
	let dir = scratch::of("transfer_assemble", "short");
	let (archive, part_list) = written(&dir, &[b"012", b"3"]);

	let error = pulled(&archive, &part_list, 6).unwrap_err();

	assert!(error.to_string().contains("hold 4 of 6 bytes"), "{error}");
	assert!(!archive.exists());
	assert!(part_list.iter().all(|part| part.path.exists()));
	assert!(!dir.join("a.tar.assembling").exists());
}
