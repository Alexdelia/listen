use crate::r#match::verify::Info;

pub(in crate::r#match) struct Found {
	pub(in crate::r#match) url: String,
	pub(in crate::r#match) info: Info,
}
