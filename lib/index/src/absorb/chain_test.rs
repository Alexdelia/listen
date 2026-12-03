use std::{
	fs,
	io::Write,
	path::{Path, PathBuf},
};

use listen_process::test_support::Reply;

use miette::miette;

use crate::{
	board::{Board, Chain},
	dump::{Incremental, Pending},
	test_support::{
		chain::{WINDOW, first, second, staged},
		pulled::pulled,
		said::said,
		scripted::Scripted,
	},
};

use super::{
	chain::each,
	stage::{self, Stage},
};

const SECOND_END: &str = "2026-08-23 00:00:02.000000+00:00";

fn planted(tag: &str, reply_list: Vec<Reply>) -> (Scripted, PathBuf) {
	let scripted = Scripted::new(tag, reply_list);
	let root = scripted.cache().join("dump");
	fs::create_dir_all(&root).unwrap();
	staged(&root, &first(), WINDOW, &|_| {});
	staged(&root, &second(), [WINDOW[1], SECOND_END], &|_| {});

	(scripted, root)
}

fn plan_without(left_out: Option<Stage>) -> Vec<Stage> {
	stage::PLAN
		.into_iter()
		.filter(|stage| Some(*stage) != left_out)
		.collect()
}

fn walked(
	scripted: &Scripted,
	root: &Path,
	plan: &[Stage],
	err: &mut (dyn Write + Send),
	fold: &mut dyn FnMut(&Incremental, &mut dyn Write) -> miette::Result<()>,
) -> miette::Result<()> {
	let (first, second): (Pending, Pending) = (first(), second());
	let board = Board::of(
		scripted.source().clock,
		plan,
		&Chain {
			byte: 2048,
			dump: 2,
		},
	)?;

	each(
		&board,
		root,
		&[&first, &second],
		&scripted.source(),
		err,
		fold,
	)
}

#[test]
fn every_pending_dump_is_pulled_unpacked_and_folded_in_order_and_what_the_fold_says_reaches_the_writer()
 {
	let (scripted, root) = planted("absorb_chain_whole", [pulled(), pulled()].concat());
	let mut err = Vec::new();
	let mut name_list = Vec::new();

	walked(
		&scripted,
		&root,
		&stage::PLAN,
		&mut err,
		&mut |incremental, writer| {
			name_list.push(incremental.name.clone());

			writeln!(writer, "folded {}", incremental.number).map_err(|error| miette!("{error}"))
		},
	)
	.unwrap();

	assert_eq!(name_list, [first().name, second().name]);
	assert_eq!(said(&err), "folded 2636\nfolded 2637\n");
	assert_eq!(scripted.script().calls().len(), 6);
}

#[test]
fn a_chain_asked_to_keep_says_what_it_keeps() {
	let (scripted, root) = planted("absorb_chain_kept", [pulled(), pulled()].concat());
	let mut err = Vec::new();

	let source = scripted.kept();
	let first = first();
	let board = Board::of(
		source.clock,
		&stage::PLAN,
		&Chain {
			byte: 2048,
			dump: 1,
		},
	)
	.unwrap();

	each(&board, &root, &[&first], &source, &mut err, &mut |_, _| {
		Ok(())
	})
	.unwrap();

	assert!(
		said(&err).contains(&format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}",
			root.join(&first.archive).display()
		)),
		"{}",
		said(&err)
	);
}

#[test]
fn a_fold_that_fails_stops_the_chain() {
	let (scripted, root) = planted("absorb_chain_unfolded", [pulled(), pulled()].concat());

	let failure = walked(
		&scripted,
		&root,
		&stage::PLAN,
		&mut Vec::new(),
		&mut |_, _| Err(miette!("cannot fold")),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "cannot fold");
}

#[test]
fn a_pull_that_fails_stops_the_chain() {
	let (scripted, root) = planted("absorb_chain_unpulled", Vec::new());

	let failure = walked(
		&scripted,
		&root,
		&stage::PLAN,
		&mut Vec::new(),
		&mut |_, _| Ok(()),
	)
	.unwrap_err();

	assert!(
		failure.to_string().starts_with("failed to execute rsync"),
		"{failure}"
	);
}

#[test]
fn a_board_planning_no_bar_for_a_stage_the_chain_needs_stops_it_before_anything_is_pulled() {
	for (tag, left_out) in [
		("download", Stage::Download),
		("verify", Stage::Verify),
		("unpack", Stage::Unpack),
		("fold", Stage::Fold),
	] {
		let (scripted, root) = planted(&format!("absorb_chain_unplanned_{tag}"), Vec::new());

		let failure = walked(
			&scripted,
			&root,
			&plan_without(Some(left_out)),
			&mut Vec::new(),
			&mut |_, _| Ok(()),
		)
		.unwrap_err();

		assert_eq!(failure.to_string(), format!("no bar was planned for {tag}"));
		assert_eq!(scripted.script().calls(), Vec::new());
	}
}
