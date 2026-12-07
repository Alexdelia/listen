use std::env::{self, VarError};

use listen_cache::flag;

use super::{
	dotenv::read,
	value::{enabled, enabled_unless_off, get, get_opt, present, required},
	var_test::ALL,
};

#[test]
fn a_set_value_is_present() {
	assert_eq!(present(Ok("value".to_owned())), Some("value".to_owned()));
}

#[test]
fn an_empty_value_is_not_present() {
	assert_eq!(present(Ok(String::new())), None);
}

#[test]
fn an_unset_value_is_not_present() {
	assert_eq!(present(Err(VarError::NotPresent)), None);
}

#[test]
fn a_found_value_is_required_as_it_is() {
	assert_eq!(required("KEY", Ok("value".to_owned())).unwrap(), "value");
}

#[test]
fn a_missing_value_names_its_key_and_where_to_add_it() {
	let error = required("KEY", Err(VarError::NotPresent)).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("KEY does not exist in .env: ")
	);
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some("add KEY=\"your value\" to .env".to_owned())
	);
}

#[test]
fn every_thin_reader_matches_the_pure_part_on_the_real_env_value() {
	read();

	for var in ALL {
		let raw = env::var(var.key());

		assert_eq!(get_opt(var), present(raw.clone()));
		assert_eq!(get(var).ok(), raw.ok());
		assert_eq!(enabled(var), flag::enabled(var.key()));
		assert_eq!(enabled_unless_off(var), flag::enabled_or(var.key(), true));
	}
}
