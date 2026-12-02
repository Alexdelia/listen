use crate::{declaration::Source, recommend::trace::artist::of};

const RECORDING: &str = "00000000-0000-0000-0000-000000000001";
const ARTIST: &str = "00000000-0000-0000-0000-0000000000a1";
const FEATURED: &str = "00000000-0000-0000-0000-0000000000a2";
const UNINDEXED: &str = "00000000-0000-0000-0000-000000000009";

fn db() -> duckdb::Connection {
	let db = duckdb::Connection::open_in_memory().unwrap();
	db.execute_batch(&format!(
		r"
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
