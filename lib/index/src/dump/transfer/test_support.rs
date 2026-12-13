use super::plan::Shape;

pub(super) const SMALL: Shape = Shape {
	checkpoint: 6,
	chunk: 3,
	min_part: 10,
	part_max: 3,
};

pub(super) fn body() -> Vec<u8> {
	(0..25).map(|byte| u8::try_from(byte).unwrap()).collect()
}
