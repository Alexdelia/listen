use jiff::civil::Date;

use crate::{
	declaration::Source,
	recommend::{
		recommendation::{Origin, Recommendation},
		trace::{
			artist::{attach, of},
			collect::Pick,
		},
	},
};

const RECORDING: &str = "00000000-0000-0000-0000-000000000001";
const ARTIST: &str = "00000000-0000-0000-0000-0000000000a1";
const FEATURED: &str = "00000000-0000-0000-0000-0000000000a2";
const UNINDEXED: &str = "00000000-0000-0000-0000-000000000009";

fn db() -> duckdb::Connection {
	let db = duckdb::Connection::open_in_memory().unwrap();
	db.execute_batch(&format!(
		"
create table recording (recording_id uinteger, mbid uuid);
create table recording_artist (recording_id uinteger, artist_mbid uuid);
insert into recording values (0, '{RECORDING}');
insert into recording_artist values (0, '{ARTIST}'), (0, '{FEATURED}');
"
	))
	.unwrap();
	db
}

fn mbid(text: &str) -> Source {
	text.parse().unwrap()
}

#[test]
fn a_recording_carries_every_artist_credited_on_it() {
	let artist = of(&db(), [mbid(RECORDING)].into_iter()).unwrap();

	assert_eq!(
		artist.get(&mbid(RECORDING)),
		Some(&vec![mbid(ARTIST), mbid(FEATURED)])
	);
}

#[test]
fn a_recording_absent_from_the_index_has_no_artist() {
	let artist = of(&db(), [mbid(UNINDEXED)].into_iter()).unwrap();

	assert!(artist.is_empty());
}

fn pick(text: &str) -> Pick {
	Pick {
		artist: Vec::new(),
		index: 0,
		recommendation: Recommendation {
			mbid: mbid(text),
			origin: Origin::WeeklyExploration {
				position: 0,
				week: Date::constant(1970, 1, 1),
			},
		},
		turn: 0,
	}
}

#[test]
fn every_pick_carries_the_artist_credited_on_its_recording() {
	let mut pick_list = [pick(RECORDING), pick(UNINDEXED)];

	attach(&db(), &mut pick_list).unwrap();

	assert_eq!(pick_list[0].artist, [mbid(ARTIST), mbid(FEATURED)]);
	assert_eq!(pick_list[1].artist, Vec::<Source>::new());
}

#[test]
fn an_index_without_credit_fails_the_attach() {
	let db = duckdb::Connection::open_in_memory().unwrap();

	drop(attach(&db, &mut [pick(RECORDING)]).unwrap_err());
}
