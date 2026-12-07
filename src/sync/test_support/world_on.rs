use std::sync::Arc;

use listen_clock::test_support::Manual;
use listen_process::Run;

use crate::{
	endpoint::test_support::Local,
	world::{
		World,
		test_support::{Heard, in_memory},
	},
};

pub(in crate::sync) fn world_on(local: &Local, run: Arc<dyn Run>) -> (World, Heard) {
	let (mut world, heard) = in_memory();
	world.clock = Arc::<Manual>::clone(&local.clock);
	world.endpoint = local.endpoint.clone();
	world.run = run;

	(world, heard)
}
