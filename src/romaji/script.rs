pub(crate) fn latin(text: &str) -> bool {
	!text.chars().any(|c| c.is_alphabetic() && !is_latin(c))
}

pub(crate) fn kana(text: &str) -> bool {
	let mut seen = false;

	for c in text.chars() {
		if !c.is_alphabetic() {
			continue;
		}

		if is_kana(c) {
			seen = true;
		} else if !is_latin(c) {
			return false;
		}
	}

	seen
}

const fn is_latin(c: char) -> bool {
	c.is_ascii_alphabetic() || matches!(c, '\u{00c0}'..='\u{024f}' | '\u{1e00}'..='\u{1eff}')
}

const fn is_kana(c: char) -> bool {
	matches!(c, '\u{3041}'..='\u{309f}' | '\u{30a0}'..='\u{30ff}')
}
