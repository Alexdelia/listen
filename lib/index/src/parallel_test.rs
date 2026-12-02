use miette::miette;

use crate::parallel::{all, both};

fn fail() -> miette::Result<()> {
	Err(miette!("stage failed"))
}

#[test]
fn what_two_stages_produce_comes_back_in_the_order_they_were_given() {
	assert_eq!(both(|| Ok(1), || Ok("two")).unwrap_or_default(), (1, "two"));
}

#[test]
fn three_stages_run_together_and_keep_their_order() {
	assert_eq!(
		all(|| Ok(1), || Ok("two"), || Ok(3.0)).unwrap_or_default(),
		(1, "two", 3.0)
	);
}

#[test]
fn a_stage_that_fails_fails_the_whole_run() {
	assert!(both(fail, || Ok(())).is_err());
	assert!(both(|| Ok(()), fail).is_err());
	assert!(all(|| Ok(()), fail, || Ok(())).is_err());
}

#[test]
fn what_a_failed_stage_said_is_what_comes_back() {
	let said = both(fail, || Ok(()))
		.err()
		.map(|e| format!("{e:?}"))
		.unwrap_or_default();

	assert!(said.contains("stage failed"), "{said}");
}
