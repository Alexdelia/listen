#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
pub(in crate::outlier) enum Match {
	Stripped,
	Exact,
}
