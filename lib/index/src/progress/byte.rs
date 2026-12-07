use indicatif::HumanBytes;

pub(crate) fn bytes(size: u64) -> String {
	HumanBytes(size).to_string()
}
