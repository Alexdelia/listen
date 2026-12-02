use chrono::NaiveDate;
use musicbrainz_rs::entity::artist::Artist;

use crate::recommend::listen_count::catalogue::{confirmed, release_date};

const ID: &str = "beff21d3-88c7-4ee0-8b7a-40b6db22c6d7";

#[test]
fn an_entity_under_the_asked_mbid_is_confirmed() {
	let artist = Artist {
		id: ID.to_string(),
		name: "Pendulum".to_string(),
		..Default::default()
	};

	assert!(confirmed(&artist.id, ID));
}

#[test]
fn a_musicbrainz_error_payload_confirms_nothing() {
	assert!(!confirmed(&Artist::default().id, ID));
	assert!(!confirmed("", ID));
}

#[test]
fn a_full_date_is_read_as_it_is() {
	assert_eq!(
		release_date("2008-05-09"),
		NaiveDate::from_ymd_opt(2008, 5, 9)
	);
}

#[test]
fn a_partial_date_falls_back_to_the_start_of_what_it_gives() {
	assert_eq!(release_date("2008"), NaiveDate::from_ymd_opt(2008, 1, 1));
	assert_eq!(release_date("2008-05"), NaiveDate::from_ymd_opt(2008, 5, 1));
	assert_eq!(
		release_date("2008-??-09"),
		NaiveDate::from_ymd_opt(2008, 1, 9)
	);
}

#[test]
fn a_date_without_a_year_is_no_date() {
	assert_eq!(release_date(""), None);
	assert_eq!(release_date("????-05-09"), None);
}

#[test]
fn an_impossible_date_is_no_date() {
	assert_eq!(release_date("2008-13-42"), None);
}
