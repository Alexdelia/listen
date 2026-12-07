use miette::miette;

use crate::parallel::{all, both};

#[derive(Clone, Copy)]
enum Outcome {
	Die,
	Fail,
	Succeed,
}

fn died() -> ! {
	panic!("stage panicked")
}

fn stage(outcome: Outcome) -> miette::Result<()> {
	match outcome {
		Outcome::Die => died(),
		Outcome::Fail => Err(miette!("stage failed")),
		Outcome::Succeed => Ok(()),
	}
}

fn two(first: Outcome, second: Outcome) -> miette::Result<((), ())> {
	both(|| stage(first), || stage(second))
}

fn three(first: Outcome, second: Outcome, third: Outcome) -> miette::Result<((), (), ())> {
	all(|| stage(first), || stage(second), || stage(third))
}

#[test]
fn what_two_stages_produce_comes_back_in_the_order_they_were_given() {
	assert_eq!(both(|| Ok(1_u8), || Ok("two")).unwrap(), (1, "two"));
}

#[test]
fn three_stages_run_together_and_keep_their_order() {
	assert_eq!(
		all(|| Ok(1_u8), || Ok("two"), || Ok(3.0_f32)).unwrap(),
		(1, "two", 3.0)
	);
}

#[test]
fn stages_that_succeed_succeed_the_whole_run() {
	two(Outcome::Succeed, Outcome::Succeed).unwrap();
	three(Outcome::Succeed, Outcome::Succeed, Outcome::Succeed).unwrap();
}

#[test]
fn a_stage_that_fails_fails_the_whole_run() {
	for (first, second) in [
		(Outcome::Fail, Outcome::Succeed),
		(Outcome::Succeed, Outcome::Fail),
	] {
		assert_eq!(two(first, second).unwrap_err().to_string(), "stage failed");
	}
	assert_eq!(
		three(Outcome::Succeed, Outcome::Fail, Outcome::Succeed)
			.unwrap_err()
			.to_string(),
		"stage failed"
	);
}

#[test]
fn what_a_failed_stage_said_is_what_comes_back() {
	let said = format!("{:?}", two(Outcome::Fail, Outcome::Succeed).unwrap_err());

	assert!(said.contains("stage failed"), "{said}");
}

#[test]
fn a_stage_that_died_says_so_and_how_to_resume() {
	let said = format!("{:?}", two(Outcome::Die, Outcome::Succeed).unwrap_err());

	assert!(said.contains("a stage died"), "{said}");
	assert!(said.contains("run again to resume"), "{said}");
}
