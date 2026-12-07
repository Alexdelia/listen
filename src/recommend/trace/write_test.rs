use crate::{
	args::{IslandArg, RecommendSort, RecommendSource},
	recommend::{
		skip::Count,
		trace::{Arg, Document, write},
	},
	world::test_support::Refusing,
};

fn island() -> IslandArg {
	IslandArg {
		allow_known_artist: false,
		ask: false,
		backtest: false,
		genre: Vec::new(),
		granularity: 1.0,
		island: None,
		popularity_damp: 0.5,
		seed: Vec::new(),
	}
}

fn document(island: &IslandArg) -> Document<'_> {
	Document {
		arg: Arg {
			island,
			limit: 10,
			sort: RecommendSort::Popularity,
			source: RecommendSource::Island,
			target: None,
			unlistened: false,
		},
		index: None,
		skip: Count {
			declared: 3,
			declined: 1,
		},
		feed: Vec::new(),
		recommendation: Vec::new(),
		skipped: &[],
	}
}

#[test]
fn the_document_is_written_as_pretty_json_ending_on_a_newline() {
	let island = island();
	let mut out = Vec::new();

	write(&document(&island), &mut out).expect("a writer that takes it");

	let text = String::from_utf8(out).expect("utf8");
	assert!(text.starts_with("{\n  \"arg\": {"), "{text}");
	assert!(text.ends_with("}\n"), "{text}");
	assert_eq!(
		serde_json::from_str::<serde_json::Value>(&text).expect("json")["skip"]["declared"],
		3_i32
	);
}

#[test]
fn a_writer_that_refuses_fails_the_write() {
	let island = island();

	assert!(write(&document(&island), &mut Refusing).is_err());
}
