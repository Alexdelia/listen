use std::collections::VecDeque;
use std::io::{self, Cursor};
use std::process::{ExitStatus, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::call::Call;
use crate::run::Run;
use crate::running::Running;
use crate::stream::Stream;
use crate::test_support::canned::Canned;
use crate::test_support::feed::Feed;
use crate::test_support::reply::Reply;

#[derive(Debug)]
struct State {
	queue: VecDeque<Reply>,
	recorded: Vec<Call>,
	written: Vec<Arc<Mutex<Vec<u8>>>>,
}

#[derive(Debug)]
pub struct Script {
	killed: Arc<AtomicUsize>,
	state: Mutex<State>,
}

impl Script {
	#[must_use = "recorded calls prove nothing until they are asserted on"]
	pub fn calls(&self) -> Vec<Call> {
		self.lock().recorded.clone()
	}

	#[must_use = "the recorded stdin proves nothing until it is asserted on"]
	pub fn fed(&self) -> Vec<Vec<u8>> {
		self.lock()
			.written
			.iter()
			.map(|sink| sink.lock().unwrap_or_else(PoisonError::into_inner).clone())
			.collect()
	}

	fn feed(&self, call: &Call) -> Option<Feed> {
		(call.stdin_stream() == Some(Stream::Piped)).then(|| {
			let sink = Arc::new(Mutex::new(Vec::new()));
			self.lock().written.push(Arc::clone(&sink));
			Feed::new(sink)
		})
	}

	#[must_use = "counting the kills does not kill, the count is there to assert on"]
	pub fn killed(&self) -> usize {
		self.killed.load(Ordering::SeqCst)
	}

	fn lock(&self) -> MutexGuard<'_, State> {
		self.state.lock().unwrap_or_else(PoisonError::into_inner)
	}

	#[must_use = "only calls run through the returned script get its replies"]
	pub fn new(reply_list: Vec<Reply>) -> Self {
		Self {
			killed: Arc::new(AtomicUsize::new(0)),
			state: Mutex::new(State {
				queue: reply_list.into(),
				recorded: Vec::new(),
				written: Vec::new(),
			}),
		}
	}

	fn take(&self, call: &Call) -> io::Result<Reply> {
		let mut state = self.lock();
		state.recorded.push(call.clone());
		state.queue.pop_front().ok_or_else(|| {
			io::Error::other(format!("no reply left for {}", call.program().display()))
		})
	}
}

impl Run for Script {
	fn output(&self, call: &Call) -> io::Result<Output> {
		let reply = self.take(call)?;
		if let Reply::Output(output) = reply {
			Ok(output)
		} else {
			Err(wrong_kind("output", &reply))
		}
	}

	fn spawn(&self, call: &Call) -> io::Result<Box<dyn Running>> {
		let reply = self.take(call)?;
		if let Reply::Spawn(spawned) = reply {
			Ok(Box::new(Canned::new(
				Arc::clone(&self.killed),
				spawned.status,
				piped_bytes(call.stderr_stream(), spawned.stderr),
				self.feed(call),
				piped_bytes(call.stdout_stream(), spawned.stdout),
			)))
		} else {
			Err(wrong_kind("spawn", &reply))
		}
	}

	fn status(&self, call: &Call) -> io::Result<ExitStatus> {
		let reply = self.take(call)?;
		if let Reply::Status(status) = reply {
			Ok(status)
		} else {
			Err(wrong_kind("status", &reply))
		}
	}
}

fn piped_bytes(stream: Option<Stream>, bytes: Vec<u8>) -> Option<Cursor<Vec<u8>>> {
	(stream == Some(Stream::Piped)).then(|| Cursor::new(bytes))
}

fn wrong_kind(wanted: &str, reply: &Reply) -> io::Error {
	io::Error::other(format!(
		"script holds a {} reply, the call wants {wanted}",
		reply.kind()
	))
}
