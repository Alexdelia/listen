use crate::r#match::redirect::canonical;

#[test]
fn canonical_replacement() {
	let body = "<link rel=\"canonical\" href=\"https://music.youtube.com/watch?v=NCuUjjBt-Qs\">";

	assert_eq!(canonical(body).as_deref(), Some("NCuUjjBt-Qs"));
}

#[test]
fn no_canonical() {
	assert_eq!(canonical("<title>gone</title>"), None);
}
