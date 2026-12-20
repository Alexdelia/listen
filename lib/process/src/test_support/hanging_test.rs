use std::io::ErrorKind;
use std::thread;

use crate::call::Call;
use crate::halt::Halt;
use crate::run::Run as _;
use crate::test_support::hanging::Hanging;

#[test]
fn output_under_a_halt_hangs_until_the_halt_is_pulled() {
	let hanging = Hanging::default();
	let halt = Halt::default();
	let call = Call::new("any");
	let kind = thread::scope(|scope| {
		let waiting = scope.spawn(|| hanging.output_under(&call, &halt).map(|_| ()));
		hanging.entered();
		halt.halt();
		waiting.join().unwrap().unwrap_err().kind()
	});
	assert_eq!(kind, ErrorKind::Interrupted);
	assert_eq!(hanging.calls(), vec![call]);
}

#[test]
fn a_call_outside_a_halt_is_refused() {
	let hanging = Hanging::default();
	assert_eq!(
		hanging.output(&Call::new("any")).unwrap_err().kind(),
		ErrorKind::Other
	);
}
