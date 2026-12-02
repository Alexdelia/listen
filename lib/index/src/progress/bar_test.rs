use crate::progress::bar::WAITING_TIME;

#[test]
fn a_waiting_stage_lines_up_with_a_running_one() {
	assert_eq!(WAITING_TIME.len(), "00:00|00:00".len());
}
