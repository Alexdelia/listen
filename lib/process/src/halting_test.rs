use std::io::ErrorKind;
use std::os::unix::process::ExitStatusExt as _;
use std::process::{ExitStatus, Output};
use std::sync::Arc;

use crate::call::Call;
use crate::halt::Halt;
use crate::halting::Halting;
use crate::run::Run;
use crate::test_support::{Reply, Script};

fn printed(stdout: &[u8]) -> Reply {
	Reply::Output(Output {
		status: ExitStatus::from_raw(0),
		stdout: stdout.to_vec(),
		stderr: Vec::new(),
	})
}

fn shared(script: &Arc<Script>) -> Arc<dyn Run> {
	let cloned: Arc<Script> = Arc::clone(script);
	cloned
}

#[test]
fn output_passes_through_until_halted_then_runs_nothing() {
	let script = Arc::new(Script::new(vec![printed(b"first"), printed(b"second")]));
	let halt = Halt::default();
	let halting = Halting::new(shared(&script), halt.clone());
	let call = Call::new("any");
	assert_eq!(halting.output(&call).unwrap().stdout, b"first");
	halt.halt();
	assert_eq!(
		halting.output(&call).unwrap_err().kind(),
		ErrorKind::Interrupted
	);
	assert_eq!(script.calls().len(), 1);
}

#[test]
fn status_passes_through_until_halted_then_runs_nothing() {
	let script = Arc::new(Script::new(vec![
		Reply::Status(ExitStatus::from_raw(0)),
		Reply::Status(ExitStatus::from_raw(0)),
	]));
	let halt = Halt::default();
	let halting = Halting::new(shared(&script), halt.clone());
	let call = Call::new("any");
	assert!(halting.status(&call).unwrap().success());
	halt.halt();
	assert_eq!(
		halting.status(&call).unwrap_err().kind(),
		ErrorKind::Interrupted
	);
	assert_eq!(script.calls().len(), 1);
}
