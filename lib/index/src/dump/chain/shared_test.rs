use std::{
	io::{self, Write},
	sync::Mutex,
	thread,
};

use super::shared::{Shared, Writer};

const LINE: usize = 200;
const WORD_LIST: [&str; 2] = ["first", "second"];

struct Piecemeal {
	written: Vec<u8>,
}

impl Write for Piecemeal {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		thread::yield_now();
		let first = buf.get(..1).unwrap_or_default();
		self.written.extend_from_slice(first);

		Ok(first.len())
	}
}

fn written_through(write: impl FnOnce(&Writer<'_>)) -> Vec<u8> {
	let mut piecemeal = Piecemeal {
		written: Vec::new(),
	};
	let writer: &mut (dyn Write + Send) = &mut piecemeal;
	write(&Mutex::new(writer));

	piecemeal.written
}

#[test]
fn what_is_written_through_it_reaches_the_writer_it_shares() {
	let written = written_through(|writer| {
		let mut shared = Shared::new(writer);
		shared.write_all(b"one ").unwrap();
		assert_eq!(shared.write(b"two").unwrap(), 1);
		writeln!(shared, "wo").unwrap();
		shared.flush().unwrap();
	});

	assert_eq!(written, b"one two\n");
}

fn whole_lines(written: Vec<u8>) {
	let text = String::from_utf8(written).unwrap();
	let mut line_list: Vec<&str> = text.lines().collect();
	line_list.sort_unstable();
	let mut expected: Vec<String> = WORD_LIST
		.iter()
		.flat_map(|word| (0..LINE).map(move |step| format!("{word} {step}")))
		.collect();
	expected.sort_unstable();
	assert_eq!(line_list, expected);
}

#[test]
fn a_formatted_line_written_while_another_thread_writes_stays_whole() {
	let written = written_through(|writer| {
		thread::scope(|scope| {
			for word in WORD_LIST {
				drop(scope.spawn(move || {
					let mut shared = Shared::new(writer);
					for step in 0..LINE {
						writeln!(shared, "{word} {step}").unwrap();
					}
				}));
			}
		});
	});

	whole_lines(written);
}

#[test]
fn a_buffer_written_while_another_thread_writes_stays_whole() {
	let written = written_through(|writer| {
		thread::scope(|scope| {
			for word in WORD_LIST {
				drop(scope.spawn(move || {
					let mut shared = Shared::new(writer);
					for step in 0..LINE {
						shared
							.write_all(format!("{word} {step}\n").as_bytes())
							.unwrap();
					}
				}));
			}
		});
	});

	whole_lines(written);
}
