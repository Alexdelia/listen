use listen_process::test_support::Reply;

use crate::test_support::reply::printed;

pub(crate) fn pulled() -> Vec<Reply> {
	vec![printed(""), printed("archive.tar: OK\n")]
}
