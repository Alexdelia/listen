use crate::{http_agent::shared, test_support::Server};

const BODY: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];

fn answering(body: &[u8]) -> Server {
	Server::answering(200, body).expect("a loopback port")
}

#[test]
fn a_binary_body_is_answered_byte_for_byte() {
	let server = answering(&BODY);

	let mut response = shared().get(&server.url()).call().expect("a 200 answer");

	assert_eq!(
		response.body_mut().read_to_vec().expect("a body"),
		BODY.to_vec()
	);
}

#[test]
fn every_path_asked_is_recorded_in_the_order_it_was_asked() {
	let server = answering(b"ok");

	for path in ["first/one", "second", "first/one"] {
		drop(
			shared()
				.get(&format!("{}/{path}", server.origin()))
				.call()
				.expect("a 200 answer"),
		);
	}

	assert_eq!(server.path_list(), ["/first/one", "/second", "/first/one"]);
}

#[test]
fn the_origin_is_the_url_without_its_closing_slash() {
	let server = answering(b"ok");

	assert_eq!(format!("{}/", server.origin()), server.url());
	assert!(server.origin().starts_with("http://127.0.0.1:"));
}

#[test]
fn a_printed_server_names_where_it_listens() {
	let server = answering(b"ok");

	assert_eq!(
		format!("{server:?}"),
		format!("Server {{ origin: {:?}, .. }}", server.origin())
	);
}
