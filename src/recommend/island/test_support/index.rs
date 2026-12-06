use crate::{
	declaration::Entry,
	recommend::{
		attraction,
		island::index::{Index, Meta},
		local::Local,
	},
};

use super::recording::{OTHER, SEED, artist, mbid, source};

pub(in crate::recommend::island) const CENTER_PLAY: f32 = 10.0;
pub(in crate::recommend::island) const HIGH_PLAY: f32 = 100.0;
pub(in crate::recommend::island) const LIBRARY: u32 = 100;

const SCHEMA: &str = "
create table recording (recording_id uinteger, mbid uuid);
create table recording_artist (recording_id uinteger, artist_mbid uuid);
create table artist_link (artist_mbid uuid, related_mbid uuid);
create table user_listen (user_id uinteger, recording_id uinteger, plays usmallint);
create table user_stat (user_id uinteger, center float, low float, high float, recording uinteger);
create table declared (mbid varchar, q utinyint);
";

pub(in crate::recommend::island) fn index(
	listen: &[(u32, u32, u32)],
	library: &[(u32, u32)],
) -> Index {
	let db = duckdb::Connection::open_in_memory().unwrap();
	attraction::declare(&db).unwrap();

	let last = listen
		.iter()
		.map(|&(_, recording, _)| recording)
		.chain([OTHER])
		.max()
		.unwrap_or(OTHER);
	let recorded: Vec<u32> = (0..=last).collect();

	db.execute_batch(&format!(
		"
{SCHEMA}
{recording_insert}
{artist_insert}
insert into declared values ('{seed}', 4);
{library_insert}
{listen_insert}
create table recording_listener as
	select recording_id, count(*)::uinteger as listener, sum(plays)::ubigint as plays
	from user_listen group by 1;
",
		recording_insert = insert("recording", &recorded, |&id| format!(
			"({id}, '{}')",
			mbid(id)
		)),
		artist_insert = insert("recording_artist", &recorded, |&id| format!(
			"({id}, '{}')",
			artist(id)
		)),
		seed = mbid(SEED),
		library_insert = insert("user_stat", library, |&(user, count)| format!(
			"({user}, {center}, 0, {high}, {count})",
			center = CENTER_PLAY.ln(),
			high = HIGH_PLAY.ln()
		)),
		listen_insert = insert("user_listen", listen, |&(user, played, plays)| format!(
			"({user}, {played}, {plays})"
		)),
	))
	.unwrap();

	Index { db, meta: meta() }
}

pub(in crate::recommend::island) fn local(declared: &[(u32, u8)], index: Index) -> Local {
	Local {
		entry: declared
			.iter()
			.map(|&(recording, quality)| Entry {
				playlist: Vec::new(),
				quality,
				source: source(recording),
			})
			.collect(),
		index,
	}
}

pub(in crate::recommend::island) fn meta() -> Meta {
	Meta {
		absorbed: 0,
		built: String::new(),
		dump: String::new(),
		gap: Vec::new(),
		own: None,
		reached: None,
		recording: 0,
		through: None,
		user: 0,
		user_listen: 0,
	}
}

fn insert<Item>(table: &str, item: &[Item], render: impl Fn(&Item) -> String) -> String {
	if item.is_empty() {
		return String::new();
	}

	format!(
		"insert into {table} values {};",
		item.iter().map(render).collect::<Vec<_>>().join(",")
	)
}
