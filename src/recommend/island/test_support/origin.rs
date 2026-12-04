use serde_json::Value;

use crate::recommend::recommendation::Origin;

pub(in crate::recommend::island) fn island_origin(origin: &Origin) -> Value {
	serde_json::to_value(origin).expect("the origin serialises")["island"].clone()
}
