use console::Term;

#[must_use]
pub fn interactive(term: &Term) -> bool {
	term.is_term()
}
