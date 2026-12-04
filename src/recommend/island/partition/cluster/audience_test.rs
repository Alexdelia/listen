use crate::recommend::island::partition::cluster::{audience::Audience, test_support::seeded};

fn close(value: f64, expected: f64) -> bool {
	(value - expected).abs() < 1e-12
}

#[test]
fn the_cosine_of_audiences_is_their_overlap_over_the_geometric_mean_of_their_sizes() {
	let seed = seeded(&[&[1, 2, 3], &[2, 3, 4, 5]]);
	let audience: Vec<Audience> = seed.iter().map(|one| Audience::of(one, 1)).collect();

	assert!(close(
		audience[0].cosine(&audience[1]),
		2.0 / 12.0_f64.sqrt()
	));
}

#[test]
fn audiences_with_nothing_in_common_have_a_cosine_of_zero() {
	let seed = seeded(&[&[1, 2], &[3, 4]]);
	let audience: Vec<Audience> = seed.iter().map(|one| Audience::of(one, 1)).collect();

	assert!(close(audience[0].cosine(&audience[1]), 0.0));
}

#[test]
fn an_audience_without_listener_has_a_cosine_of_zero_with_everyone() {
	let seed = seeded(&[&[], &[1]]);
	let audience: Vec<Audience> = seed.iter().map(|one| Audience::of(one, 1)).collect();

	assert!(close(audience[0].cosine(&audience[1]), 0.0));
	assert!(close(audience[0].cosine(&audience[0]), 0.0));
}

#[test]
fn a_listener_past_the_last_word_is_left_out_of_the_overlap() {
	let seed = seeded(&[&[1, 200], &[1, 200]]);
	let audience: Vec<Audience> = seed.iter().map(|one| Audience::of(one, 1)).collect();

	assert!(close(audience[0].cosine(&audience[1]), 1.0 / 2.0));
}

#[test]
fn listeners_a_word_apart_share_a_bit_position_without_overlapping() {
	let seed = seeded(&[&[1], &[65]]);
	let audience: Vec<Audience> = seed.iter().map(|one| Audience::of(one, 2)).collect();

	assert!(close(audience[0].cosine(&audience[1]), 0.0));
}

#[test]
fn listeners_thirty_two_bits_apart_do_not_overlap() {
	let seed = seeded(&[&[1], &[33]]);
	let audience: Vec<Audience> = seed.iter().map(|one| Audience::of(one, 1)).collect();

	assert!(close(audience[0].cosine(&audience[1]), 0.0));
}
