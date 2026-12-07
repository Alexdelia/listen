use console::strip_ansi_codes;

use crate::tag_suggestion::model::{
	announce::{announce, compiles_nccl},
	log::Log,
	test_support::planned,
};

fn announced(plan: &Log) -> String {
	let mut out = Vec::new();
	announce(&mut out, plan).unwrap();

	strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned()
}

#[test]
fn only_a_plan_building_nccl_is_announced_as_the_long_build() {
	assert!(compiles_nccl(&planned(
		&["maest", "cuda13.4-nccl-2.32.3-1"],
		&[]
	)));
	assert!(compiles_nccl(&planned(&["nccl-2.27"], &[])));
	assert!(!compiles_nccl(&planned(
		&["maest", "cuda13.4-libcublas-13.1"],
		&[]
	)));
	assert!(!compiles_nccl(&planned(&[], &[])));
}

#[test]
fn every_build_then_every_fetch_is_named_under_the_count() {
	assert_eq!(
		announced(&planned(&["maest"], &["sl-5.05"])),
		"the tag suggestion model needs 1 derivation(s) built and 1 path(s) fetched\n  maest\n  sl-5.05\n"
	);
}

#[test]
fn past_eight_names_the_rest_is_counted_instead() {
	let build = (0_u8..10)
		.map(|index| format!("drv-{index}"))
		.collect::<Vec<_>>();
	let named = build.iter().map(String::as_str).collect::<Vec<_>>();

	let said = announced(&planned(&named, &[]));

	assert!(said.contains("  drv-7\n  2 more\n"));
	assert!(!said.contains("drv-8"));
}

#[test]
fn a_plan_compiling_nccl_warns_of_the_long_build_last() {
	assert!(announced(&planned(&["nccl-2.27"], &[])).ends_with(
		"  nccl-2.27\na cold build compiles NCCL for CUDA from source, about 75 min on 8 cores\n"
	));
}
