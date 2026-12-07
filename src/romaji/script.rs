pub(crate) fn latin(text: &str) -> bool {
	!text
		.chars()
		.any(|letter| letter.is_alphabetic() && !is_latin(letter))
}

pub(crate) fn kana(text: &str) -> bool {
	let mut seen = false;

	for letter in text.chars().filter(|letter| letter.is_alphabetic()) {
		if is_kana(letter) {
			seen = true;
			continue;
		}

		if !is_latin(letter) {
			return false;
		}
	}

	seen
}

const fn is_latin(letter: char) -> bool {
	letter.is_ascii_alphabetic()
		|| matches!(letter, '\u{00c0}'..='\u{024f}' | '\u{1e00}'..='\u{1eff}')
}

const fn is_kana(letter: char) -> bool {
	matches!(letter, '\u{3041}'..='\u{309f}' | '\u{30a0}'..='\u{30ff}')
}
