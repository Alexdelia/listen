use std::fs;

use miette::miette;

use crate::{
	decide::Refuse,
	own::{
		Fold, fresh,
		test_support::{
			AAAA, BBBB, OWN, WINDOW, first, known, listen, listing, planted, pulled, second,
		},
	},
	test_support::{
		accept::Accept,
		refusing::Refusing,
		reply::{failed, printed},
		said::said,
		scripted::Scripted,
		unable::Unable,
	},
};

const NAME: &str = "Alexdelia";
const SECOND_END: &str = "2026-08-23 00:00:02.000000+00:00";

fn through(scripted: &Scripted, reached: &str, err: &mut Vec<u8>) -> Vec<(u32, usize)> {
	let mut folded = Vec::new();

	fresh(
		NAME,
		reached,
		None,
		&scripted.source(),
		err,
		&Accept,
		&mut |fold: Fold| {
			folded.push((fold.through, fold.play.len()));

			Ok(())
		},
	)
	.unwrap();

	folded
}

#[test]
fn a_listener_nobody_can_name_has_nothing_to_fold_onto() {
	let scripted = Scripted::new("fresh_nameless", vec![printed("")]);
	let mut err = Vec::new();

	let folded = through(&scripted, WINDOW[0], &mut err);

	assert_eq!(folded, Vec::new());
	assert_eq!(scripted.script().calls().len(), 1);
}

#[test]
fn counts_stopping_at_no_timestamp_get_nothing_folded_onto_them() {
	let scripted = Scripted::new("fresh_unreadable", Vec::new());
	known(scripted.cache(), NAME, OWN);
	let mut err = Vec::new();

	let folded = through(&scripted, "LATEST", &mut err);

	assert_eq!(folded, Vec::new());
	assert!(said(&err).starts_with("the counts stop at LATEST"));
	assert_eq!(scripted.script().calls(), Vec::new());
}

#[test]
fn what_cannot_be_listed_leaves_the_counts_as_they_stand() {
	let scripted = Scripted::new("fresh_unlisted", vec![failed(23, "no such module\n")]);
	known(scripted.cache(), NAME, OWN);
	let mut err = Vec::new();

	let folded = through(&scripted, WINDOW[0], &mut err);

	assert_eq!(folded, Vec::new());
	assert!(
		said(&err).starts_with("cannot read what is published, keeping the counts as they stand\n")
	);
}

#[test]
fn nothing_published_since_the_counts_were_read_leaves_them_alone() {
	let scripted = Scripted::new("fresh_nothing", vec![printed("")]);
	known(scripted.cache(), NAME, OWN);
	let mut err = Vec::new();

	let folded = through(&scripted, WINDOW[0], &mut err);

	assert_eq!(folded, Vec::new());
	assert_eq!(said(&err), "");
	assert_eq!(scripted.script().calls().len(), 1);
}

#[test]
fn a_dump_the_user_would_rather_not_download_is_not_folded() {
	let first = first();
	let scripted = Scripted::new("fresh_declined", vec![listing(&[&first])]);
	known(scripted.cache(), NAME, OWN);
	let mut err = Vec::new();
	let mut folded = 0_usize;

	fresh(
		NAME,
		WINDOW[0],
		None,
		&scripted.source(),
		&mut err,
		&Refuse,
		&mut |_| {
			folded += 1;

			Ok(())
		},
	)
	.unwrap();

	assert_eq!(folded, 0);
	assert_eq!(
		said(&err),
		"\n1 incremental dump published since those counts were read, 1.00 MiB, \
		each read once then deleted\n"
	);
	assert_eq!(scripted.script().calls().len(), 1);
}

#[test]
fn a_question_that_cannot_be_asked_stops_the_fold() {
	let first = first();
	let scripted = Scripted::new("fresh_unasked", vec![listing(&[&first])]);
	known(scripted.cache(), NAME, OWN);

	let error = fresh(
		NAME,
		WINDOW[0],
		None,
		&scripted.source(),
		&mut Vec::new(),
		&Unable,
		&mut |_| Ok(()),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "no terminal to ask on");
}

#[test]
fn every_dump_published_since_is_downloaded_and_folded_onto_the_counts() {
	let (first, second) = (first(), second());
	let scripted = Scripted::new(
		"fresh_whole",
		[vec![listing(&[&second, &first])], pulled(), pulled()].concat(),
	);
	known(scripted.cache(), NAME, OWN);
	let root = scripted.cache().join("dump");
	fs::create_dir_all(&root).unwrap();
	planted(
		&root,
		&first,
		WINDOW,
		&[listen(OWN, AAAA, "2026-08-21 10:00:00")],
	);
	planted(
		&root,
		&second,
		[WINDOW[1], SECOND_END],
		&[listen(OWN, BBBB, "2026-08-22 10:00:00")],
	);
	let mut err = Vec::new();

	let folded = through(&scripted, WINDOW[0], &mut err);

	assert_eq!(folded, [(2636, 1), (2637, 1)]);
	assert_eq!(
		said(&err),
		"\n2 incremental dump published since those counts were read, 2.00 MiB, \
		each read once then deleted\n"
	);
	assert_eq!(scripted.script().calls().len(), 7);
}

#[test]
fn a_fold_the_caller_cannot_keep_stops_the_counts() {
	let first = first();
	let scripted = Scripted::new(
		"fresh_unkept",
		[vec![listing(&[&first])], pulled()].concat(),
	);
	known(scripted.cache(), NAME, OWN);
	let root = scripted.cache().join("dump");
	fs::create_dir_all(&root).unwrap();
	planted(&root, &first, WINDOW, &[]);

	let error = fresh(
		NAME,
		WINDOW[0],
		None,
		&scripted.source(),
		&mut Vec::new(),
		&Accept,
		&mut |_| Err(miette!("stopped")),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "stopped");
}

#[test]
fn a_listener_cache_that_cannot_be_read_stops_the_fold() {
	let scripted = Scripted::new("fresh_unreadable_listener", Vec::new());
	fs::create_dir_all(scripted.cache().join("listener").join("Alexdelia.json")).unwrap();

	let error = fresh(
		NAME,
		WINDOW[0],
		None,
		&scripted.source(),
		&mut Vec::new(),
		&Accept,
		&mut |_| Ok(()),
	)
	.unwrap_err();

	assert!(error.to_string().starts_with("cannot read "), "{error}");
}

#[test]
fn a_notice_the_writer_refuses_stops_the_fold_where_it_was_said() {
	let first = first();
	let refused = |word: &str, reached: &str, reply_list| {
		let scripted = Scripted::new("fresh_refused", reply_list);
		known(scripted.cache(), NAME, OWN);

		fresh(
			NAME,
			reached,
			None,
			&scripted.source(),
			&mut Refusing::to_say(word),
			&Accept,
			&mut |_| Ok(()),
		)
		.unwrap_err()
		.to_string()
	};

	assert_eq!(
		refused("counts stop", "LATEST", Vec::new()),
		"refused to say counts stop"
	);
	assert_eq!(
		refused(
			"cannot read what is published",
			WINDOW[0],
			vec![failed(23, "no such module\n")]
		),
		"refused to say cannot read what is published"
	);
	assert_eq!(
		refused(
			"incremental dump published",
			WINDOW[0],
			vec![listing(&[&first])]
		),
		"refused to say incremental dump published"
	);
}
