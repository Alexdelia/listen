use console::Term;

#[must_use = "a question put to what is no terminal is refused, the caller has to skip it"]
pub fn interactive(term: &Term) -> bool {
	term.is_term()
}
