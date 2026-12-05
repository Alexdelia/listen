use crate::r#match::verify::Info;

pub(in crate::r#match) struct Found {
	pub info: Info,
	pub url: String,
}
