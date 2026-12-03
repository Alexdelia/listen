use console::strip_ansi_codes;

pub(in crate::absorb) fn said(out: &[u8]) -> String {
	strip_ansi_codes(&String::from_utf8_lossy(out)).into_owned()
}
