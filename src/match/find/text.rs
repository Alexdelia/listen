use wana_kana::{ConvertJapanese as _, IsJapaneseStr as _};

pub(super) fn normalize_title(title: &str) -> String {
	let mut out = String::with_capacity(title.len());
	let mut depth: u32 = 0;

	for character in title.chars() {
		match character {
			'(' | '[' | '{' | '<' => depth = depth.saturating_add(1),
			')' | ']' | '}' | '>' => depth = depth.saturating_sub(1),
			_ if depth == 0 => out.push(character),
			_ => {}
		}
	}

	normalize(&out)
}

fn normalize(text: &str) -> String {
	text.chars()
		.flat_map(char::to_lowercase)
		.filter(|character| character.is_alphanumeric())
		.collect()
}

pub(super) fn romanize(text: &str) -> Option<String> {
	if text.is_empty() || text.contains_kanji() {
		return None;
	}

	let romaji = text.to_romaji();
	if normalize(&romaji) == normalize(text) {
		return None;
	}

	Some(romaji)
}

pub(super) fn is_latin(text: &str) -> bool {
	!text.is_empty() && text.is_romaji()
}
