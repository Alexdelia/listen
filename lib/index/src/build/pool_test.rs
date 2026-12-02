use crate::build::pool::{coverage, separated};

#[test]
fn the_runner_of_the_library_is_separated_from_a_mere_fan() {
	assert!(separated(815, 426, 1019));
}

#[test]
fn a_thin_lead_is_not_separation() {
	assert!(!separated(600, 590, 1019));
}

#[test]
fn covering_little_of_the_library_is_not_separation_however_big_the_lead() {
	assert!(!separated(100, 1, 1019));
}

#[test]
fn a_lone_listener_covering_the_library_is_separated() {
	assert!(separated(1019, 0, 1019));
}

#[test]
fn coverage_is_a_percentage_of_what_is_declared() {
	assert_eq!(coverage(815, 1019), 79);
	assert_eq!(coverage(1019, 1019), 100);
}

#[test]
fn an_empty_declaration_cannot_divide_by_zero() {
	assert_eq!(coverage(0, 0), 0);
}
