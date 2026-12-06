use crate::tag_suggestion::model::log::{Log, name};

fn fed(fixture: &str) -> Log {
	let mut log = Log::default();
	for line in fixture.lines() {
		log.feed(line);
	}

	log
}

#[test]
fn a_dry_run_lists_what_would_be_built_by_name() {
	let log = fed(include_str!("fixture/dry_run.log"));

	assert_eq!(log.build(), ["sample-first", "sample-second"]);
	assert_eq!(log.fetch().len(), 0);
	assert_eq!(log.said().len(), 0);
}

#[test]
fn a_build_counts_every_build_and_download_it_announced_as_it_finishes() {
	let log = fed(include_str!("fixture/build.log"));

	assert_eq!(log.build(), ["sample-first", "sample-second"]);
	assert_eq!(log.fetch(), ["sl-5.05"]);
	assert_eq!(log.expected(), 3);
	assert_eq!(log.done(), 3);
	assert_eq!(log.current(), None);
}

#[test]
fn the_derivation_being_built_is_the_current_step() {
	let fixture = include_str!("fixture/build.log");
	let building = fixture
		.lines()
		.position(|line| line.contains("building '") && line.contains("sample-second"))
		.unwrap();

	let log = fed(&fixture
		.lines()
		.take(building + 1)
		.collect::<Vec<_>>()
		.join("\n"));

	assert_eq!(log.current(), Some("sample-second"));
	assert_eq!(log.done(), 2);
}

#[test]
fn a_failed_build_keeps_what_nix_said_about_it() {
	let log = fed(include_str!("fixture/failure.log"));

	assert_eq!(log.build(), ["sample-fail"]);
	assert_eq!(log.said().len(), 1);
	assert!(log.said()[0].contains("builder failed with exit code 3"));
}

#[test]
fn lines_that_are_not_nix_events_are_ignored() {
	let log = fed("plain text\n@nix not json\n@nix {\"action\":\"setPhase\",\"id\":1}");

	assert_eq!(log.expected(), 0);
	assert_eq!(log.said().len(), 0);
}

#[test]
fn a_store_path_is_named_without_its_hash_or_derivation_suffix() {
	assert_eq!(
		name("/nix/store/aan2xf68walqg6kgpjxgmxiycahps9zz-nccl-2.27.drv"),
		"nccl-2.27"
	);
	assert_eq!(
		name("  /nix/store/0n7j2s7fawm2m7m3zmqapsjwv8xlq3yf-sl-5.05"),
		"sl-5.05"
	);
}
