use jiff::civil::Date;

use crate::recommend::listen_count::release_date::release_date;

#[test]
fn a_full_date_is_read_as_it_is() {
	assert_eq!(release_date("2008-05-09"), Date::new(2008, 5, 9).ok());
}

#[test]
fn a_partial_date_falls_back_to_the_start_of_what_it_gives() {
	assert_eq!(release_date("2008"), Date::new(2008, 1, 1).ok());
	assert_eq!(release_date("2008-05"), Date::new(2008, 5, 1).ok());
	assert_eq!(release_date("2008-??-09"), Date::new(2008, 1, 9).ok());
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

#[test]
fn a_month_or_day_too_large_to_be_one_is_no_date() {
	assert_eq!(release_date("2008-300-09"), None);
	assert_eq!(release_date("2008-05-300"), None);
}

#[test]
fn a_year_past_9999_is_no_date() {
	assert_eq!(release_date("10000"), None);
	assert_eq!(release_date("40000"), None);
}
