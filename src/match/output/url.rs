use crate::format;

pub(in crate::r#match) fn url(url: &str) {
	println!("{}", format::url(url));
}
