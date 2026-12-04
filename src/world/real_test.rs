use std::io::Write as _;

use crate::world;

#[test]
fn main_wires_the_real_world() {
	let mut world = world::real();

	world.out.flush().unwrap();
}
