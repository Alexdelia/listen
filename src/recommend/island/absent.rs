use console::style;

pub(in crate::recommend) fn absent() {
	eprintln!(
		"{}{}{}",
		style("no island index, ").dim(),
		style("run --source island").dim().green(),
		style(" to build it").dim()
	);
}
