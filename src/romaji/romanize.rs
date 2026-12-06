use wana_kana::ConvertJapanese as _;

use super::script;

pub(crate) fn of(text: &str) -> Option<String> {
	script::kana(text).then(|| text.to_romaji())
}
