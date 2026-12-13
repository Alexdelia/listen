use std::{
	fs,
	io::Write,
	path::{Path, PathBuf},
};

use listen_process::test_support::Script;
use miette::miette;

use crate::{
	board::Board,
	dump::{
		Incremental,
		incremental::{
			Pending,
			test_support::{MEBI, archive_of, archived, pending},
		},
		stage::{MUSIC_BRAINZ, Stage},
		test_support::Served,
	},
	test_support::{
		archive::checksummed, clock::fixed, pulled::pulled, refusing::Refusing, said::said, scratch,
	},
};

use super::each::{Bar, each};

const FIRST: &str = "2636-20260822-000002";
const SECOND: &str = "2637-20260823-000003";
const FILE_LIST: [(&str, &str); 3] = [
	("SCHEMA_SEQUENCE", "1\n"),
	("START_TIMESTAMP", "2026-08-21 00:00:03.155180+00:00\n"),
	("END_TIMESTAMP", "2026-08-22 00:00:02.641933+00:00\n"),
];

fn staged(tag: &str) -> (PathBuf, [Pending; 2]) {
	placed(tag, &|archive| archive.trim_end_matches(".tar").to_owned())
}

fn shapeless(tag: &str) -> (PathBuf, [Pending; 2]) {
	placed(tag, &|_| "elsewhere".to_owned())
}

fn placed(tag: &str, inside: &dyn Fn(&str) -> String) -> (PathBuf, [Pending; 2]) {
	let root = scratch::of("chain", tag);
	fs::create_dir_all(&root).unwrap();

	let chain = [FIRST, SECOND].map(|stem| {
		let archive = archive_of(stem);
		archived(&root, &archive, &inside(&archive), &FILE_LIST);
		pad(&root.join(&archive));
		checksummed(&root, &archive);
		pending(stem, MEBI)
	});

	(root, chain)
}

fn pad(archive: &Path) {
	let held = fs::metadata(archive).unwrap().len();
	let zeros = vec![0_u8; usize::try_from(MEBI.saturating_sub(held)).unwrap()];
	let mut file = fs::OpenOptions::new().append(true).open(archive).unwrap();

	file.write_all(&zeros).unwrap();
}

fn walked(
	root: &Path,
	chain: &[Pending; 2],
	script: &Script,
	err: &mut (dyn Write + Send),
	keep: bool,
	fold: &mut dyn FnMut(&Incremental) -> miette::Result<()>,
) -> miette::Result<()> {
	let clock = fixed();
	let unasked = Served::refusing();
	let board = Board::of(&clock, &MUSIC_BRAINZ, &1)?;
	let downloading = board.start(Stage::Download)?;
	let verifying = board.start(Stage::Verify)?;
	let unpacking = board.start(Stage::Unpack)?;
	let folding = board.start(Stage::Relation)?;

	each(
		&unasked.mirror(script, &clock),
		err,
		keep,
		root,
		&chain.iter().collect::<Vec<_>>(),
		&Bar {
			downloading: &downloading,
			folding: &folding,
			unpacking: &unpacking,
			verifying: &verifying,
		},
		fold,
	)
}

#[test]
fn every_dump_of_the_chain_is_pulled_opened_folded_and_released_in_order() {
	let (root, chain) = staged("whole");
	let script = Script::new([pulled(), pulled()].concat());
	let mut err = Vec::new();
	let mut number_list = Vec::new();

	walked(
		&root,
		&chain,
		&script,
		&mut err,
		false,
		&mut |incremental| {
			number_list.push(incremental.number);

			Ok(())
		},
	)
	.unwrap();

	assert_eq!(number_list, [2636, 2637]);
	assert_eq!(script.calls().len(), 4);
	assert!(!root.join("incremental").exists());
	assert!(!root.join(archive_of(FIRST)).exists());
	assert_eq!(said(&err), "");
}

#[test]
fn what_both_sides_of_the_chain_say_reaches_the_one_writer_line_by_line() {
	let (root, chain) = staged("kept");
	let script = Script::new([pulled(), pulled()].concat());
	let mut err = Vec::new();

	walked(&root, &chain, &script, &mut err, true, &mut |_| Ok(())).unwrap();

	let said = said(&err);
	let mut line_list: Vec<&str> = said.lines().collect();
	line_list.sort_unstable();
	let mut expected: Vec<String> = chain
		.iter()
		.flat_map(|waiting| {
			[
				root.join(format!("{}.sha256", waiting.archive)),
				root.join(&waiting.archive),
				root.join("incremental"),
			]
		})
		.map(|path| format!("DECLARATIVE_LISTEN_KEEP is set, keeping {}", path.display()))
		.collect();
	expected.sort_unstable();
	assert_eq!(line_list, expected);
}

#[test]
fn a_fold_that_fails_still_releases_its_dump_and_stops_the_chain() {
	let (root, chain) = staged("failing");
	let script = Script::new([pulled(), pulled()].concat());
	let mut folded = 0_usize;

	let error = walked(&root, &chain, &script, &mut Vec::new(), false, &mut |_| {
		folded += 1;

		Err(miette!("stopped"))
	})
	.unwrap_err();

	assert_eq!(error.to_string(), "stopped");
	assert_eq!(folded, 1);
	assert!(!root.join("incremental").exists());
}

#[test]
fn a_dump_that_cannot_be_pulled_stops_the_chain_before_it_is_folded() {
	let (root, chain) = staged("unpulled");
	for waiting in &chain {
		fs::remove_file(root.join(&waiting.archive)).unwrap();
	}
	let script = Script::new(vec![]);
	let mut folded = 0_usize;

	let error = walked(&root, &chain, &script, &mut Vec::new(), false, &mut |_| {
		folded += 1;

		Ok(())
	})
	.unwrap_err();

	assert!(error.to_string().contains("answered 404"), "{error}");
	assert_eq!(folded, 0);
}

#[test]
fn a_dump_that_holds_no_dump_directory_stops_the_chain_before_it_is_folded() {
	let (root, chain) = shapeless("unopened");
	let script = Script::new([pulled(), pulled()].concat());
	let mut folded = 0_usize;

	let error = walked(&root, &chain, &script, &mut Vec::new(), false, &mut |_| {
		folded += 1;

		Ok(())
	})
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("{} held no dump directory", archive_of(FIRST))
	);
	assert_eq!(folded, 0);
}

#[test]
fn a_dump_that_cannot_be_released_stops_the_chain() {
	let (root, chain) = staged("unreleased");
	let script = Script::new([pulled(), pulled()].concat());
	let mut err = Refusing::to_say(format!("keeping {}", root.join("incremental").display()));

	let error = walked(&root, &chain, &script, &mut err, true, &mut |_| Ok(())).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!(
			"refused to say keeping {}",
			root.join("incremental").display()
		)
	);
}
