use super::{
	archive::listed,
	test_support::{LINE, OTHER, archive_of, cut_short, lines, many, truncated},
};

const OPEN: &str = "dump/2026/08/23.listens";

#[test]
fn a_name_is_found_in_the_listens_of_the_archive() {
	let archive = archive_of(&[(OPEN, &lines(&[OTHER, LINE]))]);

	assert_eq!(
		listed(&mut archive.as_slice(), "Alexdelia").unwrap(),
		Some(35598)
	);
}

#[test]
fn only_the_files_the_listens_are_kept_in_are_read() {
	let archive = archive_of(&[
		("dump/README", &lines(&[LINE])),
		("dump/2026/08/22.listens", &lines(&[OTHER])),
		(OPEN, &lines(&[LINE])),
	]);

	assert_eq!(
		listed(&mut archive.as_slice(), "Alexdelia").unwrap(),
		Some(35598)
	);
	assert_eq!(
		listed(
			&mut archive_of(&[("dump/README", &lines(&[LINE]))]).as_slice(),
			"Alexdelia"
		)
		.unwrap(),
		None
	);
}

#[test]
fn a_name_no_file_of_the_archive_holds_is_named_by_nothing() {
	let archive = archive_of(&[(OPEN, &lines(&[OTHER]))]);

	assert_eq!(listed(&mut archive.as_slice(), "Alexdelia").unwrap(), None);
}

#[test]
fn an_archive_that_is_no_zstd_stream_is_an_error() {
	let mut archive = b"definitely not a zstd stream".as_slice();

	drop(listed(&mut archive, "Alexdelia").unwrap_err());
}

#[test]
fn an_archive_cut_short_inside_a_file_is_an_error() {
	let content = lines(&[OTHER, OTHER, OTHER, OTHER]);
	let archive = truncated(&[(OPEN, &content)], 512 + 100);

	drop(listed(&mut archive.as_slice(), "Alexdelia").unwrap_err());
}

#[test]
fn an_archive_whose_stream_is_cut_inside_a_file_is_an_error() {
	let archive = cut_short(&[(OPEN, &many())]);

	drop(listed(&mut archive.as_slice(), "nobody").unwrap_err());
}
