use crate::outlier::song::similarity::Match;

#[test]
fn an_exact_match_outranks_a_stripped_one() {
	assert!(Match::Exact > Match::Stripped);
	assert_eq!(Match::Stripped.max(Match::Exact), Match::Exact);
}
