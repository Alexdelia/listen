use std::io::Write;

use clap::{Command, CommandFactory as _};
use clap_complete::{Shell, generate};
use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::args::Args;

const SHELL_WRAPPER: [&str; 3] = ["match", "outlier", "recommend"];

pub(crate) fn run(shell: Shell, out: &mut dyn Write) -> miette::Result<()> {
	let mut cmd = Args::command();
	let mut script = Vec::new();

	for bin in [env!("CARGO_BIN_NAME"), "run"] {
		generate(shell, &mut cmd, bin, &mut script);
	}

	for (name, mut wrapper) in wrapper_list(&cmd) {
		generate(shell, &mut wrapper, name, &mut script);
	}

	out.write_all(&script)
		.into_diagnostic()
		.wrap_err("failed to write the completion script")
}

fn wrapper_list(cmd: &Command) -> Vec<(&'static str, Command)> {
	SHELL_WRAPPER
		.into_iter()
		.filter_map(|name| {
			cmd.find_subcommand(name)
				.map(|sub| (name, sub.clone().name(name).bin_name(name)))
		})
		.collect()
}
