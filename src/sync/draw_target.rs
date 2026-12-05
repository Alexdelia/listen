use console::Term;
use indicatif::ProgressDrawTarget;

const REFRESH_PER_SECOND: u8 = 20;

pub(super) fn draw_target(term: &Term) -> ProgressDrawTarget {
	ProgressDrawTarget::term(term.clone(), REFRESH_PER_SECOND)
}
