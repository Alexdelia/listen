use crate::declaration::{Q_MAX, value};

pub(super) fn weight_list() -> String {
	let weight: Vec<String> = (0..=Q_MAX)
		.map(|quality| value::weight(quality).to_string())
		.collect();

	format!("[{}]", weight.join(", "))
}
