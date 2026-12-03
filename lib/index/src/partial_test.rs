use std::{cell::RefCell, fs, io::Write, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use crate::{
	partial::{EXT, write},
	test_support::{locked::Locked, refusing::Refusing, said::said, scratch},
};

#[derive(Clone, Copy)]
enum Outcome {
	Half,
	Land,
	Stuck,
	Vanish,
}

fn written(partial: &Path, content: &[u8]) -> miette::Result<()> {
	fs::write(partial, content)
		.into_diagnostic()
		.wrap_err("cannot write partial")
}

fn produced(
	dir: &Path,
	into: &Path,
	outcome: Outcome,
	locked: &RefCell<Option<Locked>>,
) -> miette::Result<()> {
	said_while_producing(dir, into, outcome, locked, false, &mut Vec::new())
}

fn said_while_producing(
	dir: &Path,
	into: &Path,
	outcome: Outcome,
	locked: &RefCell<Option<Locked>>,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	write(into, keep, err, |partial| match outcome {
		Outcome::Half => {
			written(partial, b"half")?;

			Err(miette!("interrupted"))
		}
		Outcome::Land => written(partial, b"content"),
		Outcome::Stuck => {
			written(partial, b"half")?;
			*locked.borrow_mut() = Some(Locked::new(dir));

			Err(miette!("interrupted"))
		}
		Outcome::Vanish => Ok(()),
	})
}

#[test]
fn what_was_produced_lands_under_the_final_name() {
	let dir = scratch::of("partial", "landed");
	let into = dir.join("out.parquet");

	produced(&dir, &into, Outcome::Land, &RefCell::new(None)).unwrap();

	assert_eq!(fs::read(&into).unwrap(), b"content");
	assert!(!into.with_extension(EXT).exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_half_written_file_never_reaches_the_final_name() {
	let dir = scratch::of("partial", "failed");
	let into = dir.join("out.parquet");

	let done = produced(&dir, &into, Outcome::Half, &RefCell::new(None));

	assert_eq!(done.unwrap_err().to_string(), "interrupted");
	assert!(!into.exists());
	assert!(!into.with_extension(EXT).exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_failure_is_still_the_one_reported_when_the_half_written_file_cannot_be_removed() {
	let dir = scratch::of("partial", "stuck");
	let into = dir.join("out.parquet");
	let locked = RefCell::new(None);

	let done = produced(&dir, &into, Outcome::Stuck, &locked);
	drop(locked);

	assert_eq!(done.unwrap_err().to_string(), "interrupted");
	assert!(into.with_extension(EXT).exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_produced_file_that_cannot_be_moved_says_where() {
	let dir = scratch::of("partial", "unmovable");
	let into = dir.join("missing").join("out.parquet");

	let done = produced(&dir, &into, Outcome::Vanish, &RefCell::new(None));

	assert_eq!(
		done.unwrap_err().to_string(),
		format!("cannot move into {}", into.display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_half_written_file_is_kept_and_said_when_asked_to() {
	let dir = scratch::of("partial", "kept");
	let into = dir.join("out.parquet");
	let mut out = Vec::new();

	let done = said_while_producing(
		&dir,
		&into,
		Outcome::Half,
		&RefCell::new(None),
		true,
		&mut out,
	);

	assert_eq!(done.unwrap_err().to_string(), "interrupted");
	assert_eq!(fs::read(into.with_extension(EXT)).unwrap(), b"half");
	assert_eq!(
		said(&out),
		format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			into.with_extension(EXT).display()
		)
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_failure_is_still_the_one_reported_when_the_kept_file_cannot_be_said() {
	let dir = scratch::of("partial", "kept_unsaid");
	let into = dir.join("out.parquet");

	let done = said_while_producing(
		&dir,
		&into,
		Outcome::Half,
		&RefCell::new(None),
		true,
		&mut Refusing::to_say("keeping"),
	);

	assert_eq!(done.unwrap_err().to_string(), "interrupted");
	assert!(into.with_extension(EXT).exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_half_written_file_is_removed_without_a_word_when_not_asked_to_keep() {
	let dir = scratch::of("partial", "removed_unsaid");
	let into = dir.join("out.parquet");
	let mut out = Vec::new();

	drop(said_while_producing(
		&dir,
		&into,
		Outcome::Half,
		&RefCell::new(None),
		false,
		&mut out,
	));

	assert_eq!(said(&out), "");
	assert!(!into.with_extension(EXT).exists());
	fs::remove_dir_all(&dir).unwrap();
}
