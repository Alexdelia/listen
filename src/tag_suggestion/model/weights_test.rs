use std::fs;

use crate::tag_suggestion::model::weights::present;

#[test]
fn a_weight_file_counts_as_present_only_at_its_exact_size() {
	let dir = std::env::temp_dir().join("declarative_listen_weights_present");
	let _ = fs::create_dir_all(&dir);
	let path = dir.join("config.json");
	fs::write(&path, b"1234").unwrap();

	assert!(present(&path, 4));
	assert!(!present(&path, 5));
	assert!(!present(&dir.join("missing.json"), 4));
	let _ = fs::remove_dir_all(&dir);
}
