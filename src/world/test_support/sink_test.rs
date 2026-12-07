use std::io::Write as _;

use super::sink::Sink;

#[test]
fn a_sink_keeps_everything_written_to_it_in_order() {
	let sink = Sink::default();
	let mut writer = sink.clone();

	writer.write_all(b"first ").unwrap();
	writer.write_all(b"second").unwrap();
	writer.flush().unwrap();

	assert_eq!(sink.text(), "first second");
}
