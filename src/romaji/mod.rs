mod script;
#[cfg(test)]
mod script_test;

use wana_kana::ConvertJapanese;

pub(crate) use script::{kana, latin};

pub(crate) fn of(text: &str) -> Option<String> {
	script::kana(text).then(|| text.to_romaji())
}
