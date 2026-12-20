use std::io::ErrorKind;

use crate::halt::Halt;

#[test]
fn a_fresh_halt_is_not_halted() {
	assert!(!Halt::default().is_halted());
}

#[test]
fn a_halt_pulled_halts_every_clone() {
	let halt = Halt::default();
	let clone = halt.clone();
	halt.halt();
	assert!(halt.is_halted());
	assert!(clone.is_halted());
}

#[test]
fn entering_after_a_halt_is_refused_as_interrupted() {
	let halt = Halt::default();
	halt.halt();
	assert_eq!(
		halt.enter(u32::MAX).map(|_| ()).unwrap_err().kind(),
		ErrorKind::Interrupted
	);
	assert_eq!(halt.refuse().unwrap_err().kind(), ErrorKind::Interrupted);
}

#[test]
fn an_entered_group_dropped_is_no_longer_listed() {
	let halt = Halt::default();
	let entered = halt.enter(u32::MAX).unwrap();
	assert_eq!(halt.entered_count(), 1);
	drop(entered);
	assert_eq!(halt.entered_count(), 0);
}
