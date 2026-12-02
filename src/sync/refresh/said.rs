pub(super) fn said(err: &[miette::Report]) {
	if err.is_empty() {
		return;
	}

	eprint!("\n\nerrors:\n\n");
	for e in err {
		eprintln!("{e:?}");
	}
}
