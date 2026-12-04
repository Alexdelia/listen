use listen_terminal::Screen;

use super::World;

pub(crate) fn real() -> World {
	World {
		out: Box::new(Screen),
	}
}
