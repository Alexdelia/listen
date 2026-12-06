use listen_process::{Call, Run as _};

use crate::test_support::lost::Lost;

#[test]
fn a_lost_runner_runs_nothing_and_says_it_is_lost() {
	let call = Call::new("rsync");

	assert_eq!(Lost.output(&call).unwrap_err().to_string(), "lost");
	assert_eq!(Lost.status(&call).unwrap_err().to_string(), "lost");
}

#[test]
fn a_lost_runner_spawns_a_process_with_no_pipe_that_never_comes_back() {
	let mut running = Lost.spawn(&Call::new("rsync")).unwrap();

	assert!(running.stdin().is_none());
	assert!(running.stdout().is_none());
	assert!(running.stderr().is_none());
	assert_eq!(running.kill().unwrap_err().to_string(), "lost");
	assert_eq!(running.wait().unwrap_err().to_string(), "lost");
}
