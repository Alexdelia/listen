use std::process::{ExitStatus, Output};

#[derive(Clone, Debug)]
pub enum Reply {
	Output(Output),
	Spawn(Spawned),
	Status(ExitStatus),
}

#[derive(Clone, Debug)]
pub struct Spawned {
	pub status: ExitStatus,
	pub stderr: Vec<u8>,
	pub stdout: Vec<u8>,
}

impl Reply {
	pub(super) const fn kind(&self) -> &'static str {
		match *self {
			Self::Output(_) => "output",
			Self::Spawn(_) => "spawn",
			Self::Status(_) => "status",
		}
	}
}
