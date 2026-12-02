use miette::miette;

pub(in crate::dump) struct Offer {
	pub reason: &'static str,
	pub default: bool,
}

pub(in crate::dump) fn refused() -> miette::Report {
	miette!(
		help = "the index is built from the dump, no dump means nothing to recommend from",
		"cancelled"
	)
}
