use std::{
	fs::File,
	io::{self, BufReader, Cursor, Read},
	path::Path,
};

use id3::Tag;

const MAGIC: &[u8; 3] = b"ID3";
const HEADER_LEN: usize = 10;
const ID_LEN: usize = 4;
const V3: u8 = 3;
const V4: u8 = 4;

pub(crate) fn read(path: &Path, id: &[&str]) -> id3::Result<Tag> {
	let mut reader = BufReader::new(File::open(path)?);

	kept(&mut reader, id)?.map_or_else(
		|| Tag::read_from_path(path),
		|tag| Tag::read_from2(Cursor::new(tag)),
	)
}

fn kept(reader: &mut BufReader<File>, id: &[&str]) -> io::Result<Option<Vec<u8>>> {
	let mut header = [0; HEADER_LEN];
	if !filled(reader, &mut header) {
		return Ok(None);
	}

	let version = header[3];
	let plain = header.starts_with(MAGIC) && (version == V3 || version == V4) && header[5] == 0;
	if !plain {
		return Ok(None);
	}

	let end = synchsafe(&header[6..HEADER_LEN]);
	let mut frames = Vec::new();
	let mut offset: usize = 0;

	while offset.saturating_add(HEADER_LEN) <= end {
		let mut frame = [0; HEADER_LEN];
		if !filled(reader, &mut frame) {
			return Ok(None);
		}
		if frame[0] == 0 {
			break;
		}

		let size = if version == V4 {
			synchsafe(&frame[ID_LEN..8])
		} else {
			frame_size_v3(&frame)
		};
		offset = offset.saturating_add(HEADER_LEN).saturating_add(size);
		if offset > end {
			return Ok(None);
		}

		let wanted = id.iter().any(|name| name.as_bytes() == &frame[..ID_LEN]);
		if let Some(data) = passed(reader, size, wanted)? {
			frames.extend_from_slice(&frame);
			frames.extend_from_slice(&data);
		}
	}

	Ok(Some(rebuilt(version, &frames)))
}

fn passed(reader: &mut BufReader<File>, size: usize, wanted: bool) -> io::Result<Option<Vec<u8>>> {
	if !wanted {
		return i64::try_from(size)
			.map_err(io::Error::other)
			.and_then(|skip| reader.seek_relative(skip))
			.map(|()| None);
	}

	let mut data = vec![0; size];
	reader.read_exact(&mut data).map(|()| Some(data))
}

fn filled(reader: &mut impl Read, buf: &mut [u8]) -> bool {
	reader.read_exact(buf).is_ok()
}

fn rebuilt(version: u8, frames: &[u8]) -> Vec<u8> {
	let mut tag = Vec::with_capacity(HEADER_LEN.saturating_add(frames.len()));
	tag.extend_from_slice(MAGIC);
	tag.extend_from_slice(&[version, 0, 0]);
	tag.extend_from_slice(&synchsafe_bytes(frames.len()));
	tag.extend_from_slice(frames);

	tag
}

pub(super) fn synchsafe(bytes: &[u8]) -> usize {
	bytes.iter().fold(0_usize, |size, byte| {
		(size << 7_u32) | usize::from(byte & 0x7f)
	})
}

pub(super) fn synchsafe_bytes(size: usize) -> [u8; 4] {
	[21, 14, 7, 0].map(|shift| u8::try_from((size >> shift) & 0x7f).unwrap_or_default())
}

fn frame_size_v3(frame: &[u8; HEADER_LEN]) -> usize {
	frame[ID_LEN..8]
		.iter()
		.fold(0_usize, |size, byte| (size << 8_u32) | usize::from(*byte))
}
