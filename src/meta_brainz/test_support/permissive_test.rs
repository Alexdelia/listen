use crate::meta_brainz::test_support::permissive;

#[test]
fn a_permissive_limiter_lets_a_burst_of_requests_through() {
	let limiter = permissive();

	assert!((0_u16..1000_u16).all(|_| limiter.check().is_ok()));
}
