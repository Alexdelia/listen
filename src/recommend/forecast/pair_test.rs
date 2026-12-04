use crate::recommend::forecast::pair::pair;

#[test]
fn two_values_come_out_together() {
	assert_eq!(pair::<_, _, String>(Ok(1_u8), Ok("two")), Ok((1_u8, "two")));
}

#[test]
fn the_first_error_is_the_one_kept() {
	assert_eq!(
		pair::<u8, u8, &str>(Err("first"), Err("second")),
		Err("first")
	);
}

#[test]
fn an_error_in_the_second_alone_is_kept() {
	assert_eq!(pair::<u8, u8, &str>(Ok(1_u8), Err("second")), Err("second"));
}
