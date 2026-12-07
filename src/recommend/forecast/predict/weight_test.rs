use crate::recommend::forecast::predict::weight::weight_list;

#[test]
fn the_weight_of_every_q_is_listed_in_order_as_a_sql_list() {
	assert_eq!(weight_list(), "[-0.9, 0, 0.4, 0.8, 1]");
}
