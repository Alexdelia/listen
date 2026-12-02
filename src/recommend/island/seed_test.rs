use crate::{
	declaration::Entry,
	recommend::{
		attraction,
		island::{
			index::{Index, Meta},
			seed::load,
		},
	},
};

const DECLARED: &str = "00000000-0000-0000-0000-000000000001";
const CENTER_PLAY: f32 = 10.0;
const HIGH_PLAY: f32 = 100.0;

fn index(listen: &[(u32, u32)]) -> Index {
	let db = duckdb::Connection::open_in_memory().unwrap();
	attraction::declare(&db).unwrap();

	db.execute_batch(&format!(
		r"
create table recording (recording_id uinteger, mbid uuid);
create table user_listen (user_id uinteger, recording_id uinteger, plays usmallint);
create table user_stat (user_id uinteger, center float, low float, high float, recording uinteger);
insert into recording values (0, '{DECLARED}');
insert into user_stat select range, {center}, 0, {high}, 100 from range({member});
{listen}
",
		center = CENTER_PLAY.ln(),
		high = HIGH_PLAY.ln(),
		member = listen.len(),
		listen = if listen.is_empty() {
			String::new()
		} else {
			format!(
				"insert into user_listen values {row};",
				row = listen
					.iter()
					.map(|(user, plays)| format!("({user}, 0, {plays})"))
					.collect::<Vec<_>>()
					.join(",")
			)
		},
	))
	.unwrap();

	Index {
		db,
		meta: Meta {
			built: String::new(),
			dump: String::new(),
			own: None,
			reached: None,
			through: None,
			gap: Vec::new(),
			absorbed: 0,
			user: 0,
			recording: 1,
			user_listen: 0,
		},
	}
}

fn declaration() -> Vec<Entry> {
	vec![Entry {
		s: DECLARED.parse().unwrap(),
		q: 4,
		playlist: Vec::new(),
	}]
}

#[test]
fn every_listener_of_a_declared_recording_carries_its_own_attraction() {
	let library = load(&declaration(), &index(&[(0, 100), (1, 1)])).unwrap();
	let seed = library.seed.first().unwrap();

	assert_eq!(seed.listener.len(), 2);
	assert!(seed.listener[0].weight > 0.0);
	assert!(seed.listener[1].weight < 0.0);
}

#[test]
fn a_declared_recording_nobody_listened_to_is_unsupported() {
	let library = load(&declaration(), &index(&[])).unwrap();

	assert!(library.seed.is_empty());
	assert_eq!(library.unsupported(), 1);
}
