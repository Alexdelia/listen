use jiff::civil::Date;

use crate::{
	declaration::Source,
	recommend::{
		feed::Feed as _,
		queue::Queue,
		recommendation::{Origin, Recommendation},
		skip::Skip,
	},
};

fn recommendation(nibble: u8) -> Recommendation {
	Recommendation {
		mbid: Source::from_bytes([nibble; 16]),
		origin: Origin::WeeklyExploration {
			week: Date::constant(1970, 1, 1),
			position: nibble.into(),
		},
	}
}

#[test]
fn recommendations_come_out_in_the_order_they_went_in() {
	let mut queue = Queue::new(vec![recommendation(1), recommendation(2)]);
	let mut seen = Vec::new();

	while let Ok(Some(recommendation)) = queue.next(&Skip::default()) {
		seen.push(recommendation.mbid.as_bytes()[0]);
	}

	assert_eq!(seen, vec![1, 2]);
}
