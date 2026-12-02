use console::Term;

#[must_use]
pub fn interactive() -> bool {
	Term::stderr().is_term()
}
