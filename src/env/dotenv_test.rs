use std::path::PathBuf;

use super::dotenv::{complaint_of, load, read, refusal};

#[test]
fn a_loaded_dotenv_has_no_complaint() {
	assert_eq!(complaint_of(Ok(PathBuf::from(".env"))), None);
}

#[test]
fn a_dotenv_that_failed_to_load_is_a_complaint() {
	let failure = dotenvy::Error::LineParse("broken".to_owned(), 1);

	assert!(complaint_of(Err(failure)).is_some());
}

#[test]
fn no_complaint_is_no_refusal() {
	refusal(None).unwrap();
}

#[test]
fn a_complaint_is_refused_with_the_dotenv_file_and_how_to_fix_it() {
	let error = refusal(Some("no such file")).unwrap_err();

	assert_eq!(error.to_string(), ".env: no such file");
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some("please copy .env.example to .env and fill in the values".to_owned())
	);
}

#[test]
fn load_answers_the_same_twice_on_the_real_dotenv() {
	read();

	assert_eq!(load().is_ok(), load().is_ok());
}
