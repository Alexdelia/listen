use std::fs;

use serde_json::{Value, json};

use crate::{
	declaration::Source,
	recommend::{
		feed::Feed as _,
		forecast::{
			diversify::{Pick, Stream, stream},
			shape::Near,
			test_support::{SHOWN_AT, clock, pick},
		},
		log::Log,
		recommendation::Recommendation,
		skip::Skip,
	},
	test_support::Scratch,
};

fn drain(stream: &mut Stream, skip: &Skip) -> Vec<u8> {
	let mut served = Vec::new();
	while let Ok(Some(recommendation)) = stream.next(skip) {
		served.push(recommendation.mbid.as_bytes()[0]);
	}
	served
}

fn served(recommendation: Recommendation) -> Value {
	serde_json::to_value(recommendation.origin).unwrap()["forecast"].take()
}

#[test]
fn the_best_expected_rating_is_served_first() {
	let mut stream = stream(
		vec![pick(1, 60.0, 0), pick(2, 80.0, 1)],
		false,
		Log::off(),
		clock(),
	);

	assert_eq!(drain(&mut stream, &Skip::default()).first(), Some(&2));
}

#[test]
fn a_near_copy_of_what_was_served_waits_behind_another_region() {
	let mut stream = stream(
		vec![pick(1, 80.0, 0), pick(2, 75.0, 0), pick(3, 70.0, 1)],
		false,
		Log::off(),
		clock(),
	);

	assert_eq!(drain(&mut stream, &Skip::default()), vec![1, 3, 2]);
}

#[test]
fn a_much_better_near_copy_still_beats_a_weak_other_region() {
	let mut stream = stream(
		vec![pick(1, 90.0, 0), pick(2, 88.0, 0), pick(3, 60.0, 1)],
		false,
		Log::off(),
		clock(),
	);

	assert_eq!(drain(&mut stream, &Skip::default()), vec![1, 2, 3]);
}

#[test]
fn a_pick_declared_or_declined_meanwhile_is_never_served() {
	let mut skip = Skip::default();
	assert!(skip.fresh(Source::from_bytes([1; 16])));
	let mut stream = stream(
		vec![pick(1, 80.0, 0), pick(2, 70.0, 1)],
		false,
		Log::off(),
		clock(),
	);

	assert_eq!(drain(&mut stream, &skip), vec![2]);
}

#[test]
fn a_pool_with_nothing_left_ends_the_feed() {
	let mut skip = Skip::default();
	assert!(skip.fresh(Source::from_bytes([1; 16])));
	let mut stream = stream(vec![pick(1, 80.0, 0)], false, Log::off(), clock());

	assert!(matches!(stream.next(&skip), Ok(None)));
}

#[test]
fn every_served_pick_is_logged_with_what_scored_it() {
	let scratch = Scratch::new("logged");
	let path = scratch.path().join("forecast.jsonl");
	let mut stream = stream(
		vec![pick(1, 80.0, 0), pick(2, 70.0, 1)],
		true,
		Log::file(path.clone()),
		clock(),
	);

	assert_eq!(drain(&mut stream, &Skip::default()), vec![1, 2]);
	let content = fs::read_to_string(&path).unwrap_or_default();

	assert_eq!(content.lines().count(), 2);
	assert!(content.contains("\"expected\":80"), "{content}");
	assert!(content.contains("\"allow_known_artist\":true"), "{content}");
	assert!(
		content.contains(&format!("\"shown_at\":\"{SHOWN_AT}\"")),
		"{content}"
	);
}

#[test]
fn a_pick_that_cannot_be_logged_is_not_served() {
	let scratch = Scratch::new("unloggable");
	let mut stream = stream(
		vec![pick(1, 80.0, 0)],
		false,
		Log::file(scratch.path().to_path_buf()),
		clock(),
	);

	assert!(stream.next(&Skip::default()).is_err());
}

#[test]
fn a_pick_carries_the_redundancy_it_was_chosen_with() {
	let mut stream = stream(
		vec![pick(1, 80.0, 0), pick(2, 75.0, 0), pick(3, 70.0, 1)],
		false,
		Log::off(),
		clock(),
	);
	let mut chosen = Vec::new();
	while let Ok(Some(recommendation)) = stream.next(&Skip::default()) {
		chosen.push(served(recommendation));
	}

	let last = chosen.last().unwrap();

	let redundancy = last["redundancy"].as_f64().unwrap();
	let worth = last["worth"].as_f64().unwrap();

	assert!((redundancy - 1.0).abs() < 1e-4_f64, "{redundancy}");
	assert!((worth - 55.0).abs() < 1e-3_f64, "{worth}");
	assert_eq!(
		chosen
			.iter()
			.map(|one| one["position"].clone())
			.collect::<Vec<_>>(),
		vec![json!(0_u64), json!(1_u64), json!(2_u64)]
	);
}

#[test]
fn a_pick_carries_what_it_was_scored_with_and_what_it_is_near() {
	let mut stream = stream(
		vec![Pick {
			near: vec![Near {
				mbid: Source::from_bytes([9; 16]),
				quality: 3,
			}],
			..pick(1, 80.0, 0)
		}],
		false,
		Log::off(),
		clock(),
	);

	let only = served(stream.next(&Skip::default()).unwrap().unwrap());

	assert_eq!(
		only["near"],
		json!([{"q": 3_u8, "mbid": Source::from_bytes([9; 16]), "label": null}])
	);
	assert!((only["expected"].as_f64().unwrap() - 80.0).abs() < 1e-4_f64);
	assert!((only["raw"].as_f64().unwrap() - 80.0).abs() < 1e-4_f64);
	assert_eq!(only["support"], json!(5_u32));
}
