use listen_process::Call;
use miette::miette;

use super::log::Log;

pub(super) const NIX: &str = "nix";
pub(super) const EXPRESSION: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/maest");

pub(super) fn call(argument: &[&str]) -> Call {
	Call::new(NIX)
		.argument_list([
			"--extra-experimental-features",
			"nix-command",
			"build",
			"--file",
			EXPRESSION,
			"--log-format",
			"internal-json",
		])
		.argument_list(argument.iter().copied())
}

pub(super) fn failed(step: &str, log: &Log) -> miette::Report {
	miette!(
		help = format!("rerun by hand: {NIX} build --file {EXPRESSION}"),
		"failed to {step} the tag suggestion model\n{said}",
		said = log.said().join("\n")
	)
}
