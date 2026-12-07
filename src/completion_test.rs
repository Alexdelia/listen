use clap::CommandFactory as _;
use clap_complete::{Shell, generate};

use crate::{args::Args, completion, world::test_support::Refusing};

fn written(shell: Shell) -> String {
	let mut out = Vec::new();

	completion::run(shell, &mut out).unwrap();

	String::from_utf8(out).unwrap()
}

fn expected(shell: Shell) -> String {
	let mut script = Vec::new();
	let mut command = Args::command();

	for bin in ["declarative_listen", "run"] {
		generate(shell, &mut command, bin, &mut script);
	}

	for name in ["match", "outlier", "recommend"] {
		let mut wrapper = command
			.find_subcommand(name)
			.unwrap()
			.clone()
			.name(name)
			.bin_name(name);

		generate(shell, &mut wrapper, name, &mut script);
	}

	String::from_utf8(script).unwrap()
}

#[test]
fn both_bins_come_first_then_the_wrappers() {
	for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
		assert_eq!(written(shell), expected(shell));
	}
}

#[test]
fn the_bash_script_names_every_wrapper() {
	let script = written(Shell::Bash);

	assert!(script.starts_with("_declarative_listen() {"));
	for function in ["_run() {", "_match() {", "_outlier() {", "_recommend() {"] {
		assert!(script.contains(function), "{function}");
	}
}

#[test]
fn a_refusing_writer_is_reported() {
	let error = completion::run(Shell::Bash, &mut Refusing).unwrap_err();

	assert_eq!(error.to_string(), "failed to write the completion script");
}
