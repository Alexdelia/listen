use console::style;

use crate::{declaration::Q, format};

pub(in crate::r#match) fn already_declared(q: &str) {
	let q = q.parse::<Q>().map_or_else(
		|_| style(format!("q{q}")).dim().to_string(),
		|q| format::q_style(q).apply_to(format!("q{q}")).to_string(),
	);

	println!("{} {q}", style("already declared").bold());
}
