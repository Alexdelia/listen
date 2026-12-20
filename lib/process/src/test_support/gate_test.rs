use std::os::unix::process::ExitStatusExt as _;
use std::process::{ExitStatus, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use crate::call::Call;
use crate::run::Run as _;
use crate::test_support::gate::Gate;
use crate::test_support::{Reply, Script};

#[test]
fn output_answers_only_once_the_gate_is_open() {
	let script = Arc::new(Script::new(vec![Reply::Output(Output {
		status: ExitStatus::from_raw(0),
		stdout: b"through".to_vec(),
		stderr: Vec::new(),
	})]));
	let gate = Gate::new(script);
	let answered = AtomicBool::new(false);
	let stdout = thread::scope(|scope| {
		let waiting = scope.spawn(|| {
			let output = gate.output(&Call::new("any")).unwrap();
			answered.store(true, Ordering::SeqCst);
			output.stdout
		});
		gate.entered();
		assert!(!answered.load(Ordering::SeqCst));
		gate.open();
		waiting.join().unwrap()
	});
	assert_eq!(stdout, b"through");
}
