use listen_index::own::Gap;

use crate::{
	outlier::gap::say::{Hole, holed},
	world::test_support::RefusingOn,
};

#[test]
fn an_out_that_refuses_a_window_line_stops_the_summary_after_its_headline() {
	let gap = Gap {
		from: "2026-07-12 00:00:04".to_owned(),
		to: "2026-07-23 00:00:03".to_owned(),
	};

	let error = holed(&mut RefusingOn("to"), &[Hole { day: 11, gap: &gap }]).unwrap_err();

	assert_eq!(error.to_string(), "refused");
}
