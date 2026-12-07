use std::collections::BTreeSet;

use crate::{
	declaration::Quality,
	recommend::{
		forecast::{predict, preference},
		known_artist,
	},
};

use super::mbid::{artist, mbid};

const CENTER_PLAY: f32 = 10.0;

const SCHEMA: &str = "
create table recording (recording_id uinteger, mbid uuid);
create table recording_artist (recording_id uinteger, artist_mbid uuid);
create table artist_link (artist_mbid uuid, related_mbid uuid);
create table user_listen (user_id uinteger, recording_id uinteger, plays usmallint);
create table user_stat (user_id uinteger, center float, low float, high float, recording uinteger);
";

pub(in crate::recommend::forecast) fn db(
	listen: &[(u32, u32, u16)],
	declared: &[(u32, Quality)],
	shared_artist: &[(u32, u32)],
) -> duckdb::Connection {
	let db = duckdb::Connection::open_in_memory().unwrap();
	db.execute_batch(&index_sql(listen, declared, shared_artist))
		.unwrap();
	declare(&db, declared);

	preference::declare(&db).unwrap();
	known_artist::declare(&db, false).unwrap();
	predict::prepare(&db).unwrap();

	db
}

fn declare(db: &duckdb::Connection, declared: &[(u32, Quality)]) {
	db.execute_batch("create or replace temp table declared (mbid varchar, q utinyint);")
		.unwrap();
	for &(recording, quality) in declared {
		assert_eq!(
			db.execute(
				"insert into declared values (?, ?)",
				duckdb::params![mbid(recording).to_string(), quality],
			)
			.unwrap(),
			1
		);
	}
}

fn index_sql(
	listen: &[(u32, u32, u16)],
	declared: &[(u32, Quality)],
	shared_artist: &[(u32, u32)],
) -> String {
	let recording_set: BTreeSet<u32> = listen
		.iter()
		.map(|&(_, recording, _)| recording)
		.chain(declared.iter().map(|&(recording, _)| recording))
		.collect();
	let user_set: BTreeSet<u32> = listen.iter().map(|&(user, _, _)| user).collect();

	[
		SCHEMA.to_owned(),
		insert(
			"recording",
			recording_set
				.iter()
				.map(|&recording| format!("({recording}, '{}')", mbid(recording))),
		),
		insert(
			"recording_artist",
			recording_set
				.iter()
				.map(|&recording| format!("({recording}, '{}')", artist(recording, shared_artist))),
		),
		insert(
			"user_listen",
			listen
				.iter()
				.map(|&(user, recording, plays)| format!("({user}, {recording}, {plays})")),
		),
		insert(
			"user_stat",
			user_set.iter().map(|&user| {
				format!(
					"({user}, {center}, 0, {center}, 100)",
					center = CENTER_PLAY.ln()
				)
			}),
		),
	]
	.concat()
}

fn insert(table: &str, row: impl Iterator<Item = String>) -> String {
	format!(
		"insert into {table} values {};\n",
		row.collect::<Vec<_>>().join(", ")
	)
}
