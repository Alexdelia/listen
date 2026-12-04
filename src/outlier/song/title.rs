use super::word::word;

const BRACKET_OPEN: [char; 7] = ['(', '[', '{', '<', '（', '【', '「'];
const BRACKET_CLOSE: [char; 7] = [')', ']', '}', '>', '）', '】', '」'];

const VERSION_MARKER: [&str; 16] = [
	"remix",
	"mix",
	"edit",
	"version",
	"ver",
	"live",
	"cover",
	"instrumental",
	"inst",
	"acoustic",
	"remaster",
	"remastered",
	"vip",
	"extended",
	"official",
	"video",
];

const VERSION_MARKER_FRAGMENT: [&str; 7] = [
	"インスト",
	"リミックス",
	"カバー",
	"アレンジ",
	"バージョン",
	"ライブ",
	"ライヴ",
];

pub(super) fn stripped(title: &str) -> String {
	let mut part = word(remove_edge_bracket(title));
	let marker = part
		.iter()
		.rev()
		.take_while(|each| is_version_marker(each))
		.count();

	part.truncate(part.len().saturating_sub(marker));

	part.join(" ")
}

fn remove_edge_bracket(title: &str) -> &str {
	let mut rest = title.trim();

	while let Some(inner) = without_edge_bracket(rest) {
		rest = inner.trim();
	}

	rest
}

fn without_edge_bracket(text: &str) -> Option<&str> {
	if text
		.chars()
		.next_back()
		.is_some_and(|last| BRACKET_CLOSE.contains(&last))
	{
		return text.get(..matching_open(text)?);
	}

	if text
		.chars()
		.next()
		.is_some_and(|first| BRACKET_OPEN.contains(&first))
	{
		return text.get(matching_close(text)?..);
	}

	None
}

fn matching_open(text: &str) -> Option<usize> {
	balanced(text.char_indices().rev(), &BRACKET_CLOSE, &BRACKET_OPEN).map(|(at, _)| at)
}

fn matching_close(text: &str) -> Option<usize> {
	balanced(text.char_indices(), &BRACKET_OPEN, &BRACKET_CLOSE)
		.map(|(at, closing)| at.saturating_add(closing.len_utf8()))
}

fn balanced(
	mut character: impl Iterator<Item = (usize, char)>,
	deeper: &[char],
	shallower: &[char],
) -> Option<(usize, char)> {
	let mut depth = 0_usize;

	character.find(|&(_, candidate)| {
		if deeper.contains(&candidate) {
			depth = depth.saturating_add(1);
			false
		} else if shallower.contains(&candidate) {
			depth = depth.saturating_sub(1);
			depth == 0
		} else {
			false
		}
	})
}

fn is_version_marker(word: &str) -> bool {
	VERSION_MARKER.contains(&word)
		|| VERSION_MARKER_FRAGMENT
			.iter()
			.any(|marker| word.contains(marker))
}
