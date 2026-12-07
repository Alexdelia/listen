use listen_agent::test_support::{Answer, Server};

use crate::{
	endpoint::Endpoint,
	world::{
		World,
		test_support::{Heard, in_memory},
	},
};

pub(in crate::recommend) fn served(answer_list: Vec<Answer>) -> (World, Heard, Server) {
	let server = Server::in_turn(answer_list).expect("a loopback port");
	let (mut world, heard) = in_memory();
	world.endpoint = Endpoint::pointed_at(server.origin());

	(world, heard, server)
}
