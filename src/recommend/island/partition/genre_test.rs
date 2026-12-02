use crate::recommend::island::partition::genre::describes_a_genre;

#[test]
fn a_scene_is_a_genre() {
	assert!(describes_a_genre("touhou"));
	assert!(describes_a_genre("drum and bass"));
}

#[test]
fn a_placeholder_names_nothing() {
	assert!(!describes_a_genre("music"));
	assert!(!describes_a_genre("unknown"));
	assert!(!describes_a_genre(""));
}

#[test]
fn an_attribute_is_not_a_genre() {
	assert!(!describes_a_genre("meter:4/4"));
	assert!(!describes_a_genre("bpm:130"));
	assert!(!describes_a_genre("vocal:true"));
}
