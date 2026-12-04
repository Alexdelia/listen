use super::sink::Sink;
use crate::world::World;

pub(crate) fn in_memory() -> (World, Sink) {
	let out = Sink::default();

	(
		World {
			out: Box::new(out.clone()),
		},
		out,
	)
}
