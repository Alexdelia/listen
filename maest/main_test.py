import io
import json
import runpy
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Self

import numpy as np
import pytest
import torch

from maest import main

LOGIT = torch.tensor([[0.0, 2.0], [0.0, -2.0], [0.0, 0.5]])
ID2LABEL = {0: "Rock---Punk", 1: "Electronic---House"}


class FakeRun:
	def __init__(self, pcm: bytes) -> None:
		self.pcm = pcm
		self.call_list: list[tuple[list[str], dict[str, object]]] = []

	def __call__(
		self, argument_list: list[str], **option: object
	) -> subprocess.CompletedProcess[bytes]:
		self.call_list.append((argument_list, option))
		return subprocess.CompletedProcess(argument_list, 0, self.pcm)


@dataclass
class FakeFeature:
	device_list: list[str]

	def to(self, device: str) -> dict[str, torch.Tensor]:
		self.device_list.append(device)
		return {"input_values": torch.zeros(1)}


@dataclass
class FakeExtractor:
	call_list: list[tuple[int, int, str]] = field(default_factory=list)
	device_list: list[str] = field(default_factory=list)

	def __call__(
		self, clip_list: list[main.Signal], *, sampling_rate: int, return_tensors: str
	) -> FakeFeature:
		self.call_list.append((len(clip_list), sampling_rate, return_tensors))
		return FakeFeature(self.device_list)


@dataclass
class FakeConfig:
	id2label: dict[int, str]


@dataclass
class FakeOutput:
	logits: torch.Tensor


@dataclass
class FakeModel:
	config: FakeConfig = field(default_factory=lambda: FakeConfig(ID2LABEL))
	device_list: list[str] = field(default_factory=list)
	evaluated: bool = False

	def to(self, device: str) -> Self:
		self.device_list.append(device)
		return self

	def eval(self) -> Self:
		self.evaluated = True
		return self

	def __call__(self, **inputs: torch.Tensor) -> FakeOutput:
		assert set(inputs) == {"input_values"}
		return FakeOutput(LOGIT)


@dataclass
class Loaded:
	extractor: FakeExtractor = field(default_factory=FakeExtractor)
	model: FakeModel = field(default_factory=FakeModel)
	weight_list: list[tuple[str, object]] = field(default_factory=list)

	def load_extractor(self, weights: str, **option: object) -> FakeExtractor:
		self.weight_list.append((weights, option))
		return self.extractor

	def load_model(self, weights: str, **option: object) -> FakeModel:
		self.weight_list.append((weights, option))
		return self.model


def backend(pcm: bytes, loaded: Loaded, *, cuda: bool) -> main.Backend:
	return main.Backend(
		run=FakeRun(pcm),
		cuda=lambda: cuda,
		extractor=loaded.load_extractor,
		model=loaded.load_model,
	)


def pcm(second: int) -> bytes:
	return np.ones(second * main.RATE, dtype=np.float32).tobytes()


def test_ffmpeg_is_run_with_the_exact_argv() -> None:
	run = FakeRun(pcm(1))
	main.decode("song.mp3", run)
	assert run.call_list == [
		(
			[
				"ffmpeg",
				"-v",
				"quiet",
				"-i",
				"song.mp3",
				"-ac",
				"1",
				"-ar",
				"16000",
				"-f",
				"f32le",
				"-",
			],
			{"check": True, "stdout": subprocess.PIPE},
		)
	]


def test_decode_reads_the_pcm_as_float32() -> None:
	pcm = np.array([0.5, -1.0], np.float32).tobytes()
	signal = main.decode("song.mp3", FakeRun(pcm))
	assert signal.dtype == np.float32
	assert signal.tolist() == [0.5, -1.0]


def test_middle_keeps_the_centered_span() -> None:
	assert main.middle(np.arange(10, dtype=np.float32), 4).tolist() == [3, 4, 5, 6]


def test_middle_keeps_everything_when_shorter_than_the_span() -> None:
	assert main.middle(np.arange(3, dtype=np.float32), 4).tolist() == [0, 1, 2]


def test_windows_is_one_window_when_short() -> None:
	signal = np.arange(main.WINDOW_SECOND * main.RATE, dtype=np.float32)
	clip_list = main.windows(signal)
	assert len(clip_list) == 1
	assert np.array_equal(clip_list[0], signal)


def test_windows_are_three_evenly_spread_otherwise() -> None:
	length = main.WINDOW_SECOND * main.RATE
	signal = np.arange(length * 2, dtype=np.float32)
	clip_list = main.windows(signal)
	assert [len(clip) for clip in clip_list] == [length] * 3
	assert [int(clip[0]) for clip in clip_list] == [0, length // 2, length]


def test_the_probability_is_the_mean_sigmoid_over_windows() -> None:
	logit = torch.tensor([[0.0, 2.0], [0.0, 0.5]])
	assert main.mean_sigmoid(logit) == pytest.approx([0.5, 0.7516282045898685])


def test_labels_map_each_probability_by_index() -> None:
	assert main.labelled([0.25, 0.75], ID2LABEL) == {
		"Rock---Punk": 0.25,
		"Electronic---House": 0.75,
	}


def test_scores_map_labels_to_the_mean_sigmoid_over_windows() -> None:
	loaded = Loaded()
	score = main.scores("song.mp3", "weights", backend(pcm(120), loaded, cuda=False))
	assert score == pytest.approx(
		{"Rock---Punk": 0.5, "Electronic---House": 0.5408197770672848}
	)
	assert loaded.extractor.call_list == [(3, main.RATE, "pt")]
	assert loaded.weight_list == [
		("weights", {"trust_remote_code": True}),
		("weights", {"trust_remote_code": True}),
	]
	assert loaded.model.evaluated


def test_cpu_is_picked_when_cuda_is_not_available() -> None:
	loaded = Loaded()
	main.scores("song.mp3", "weights", backend(pcm(1), loaded, cuda=False))
	assert loaded.model.device_list == ["cpu"]
	assert loaded.extractor.device_list == ["cpu"]


def test_cuda_is_picked_when_available() -> None:
	loaded = Loaded()
	main.scores("song.mp3", "weights", backend(pcm(1), loaded, cuda=True))
	assert loaded.model.device_list == ["cuda"]
	assert loaded.extractor.device_list == ["cuda"]


def test_an_empty_decode_exits_with_the_message() -> None:
	with pytest.raises(SystemExit) as exit_info:
		main.scores("song.mp3", "weights", backend(b"", Loaded(), cuda=False))
	assert exit_info.value.code == "no audio decoded from song.mp3"


def test_the_scores_are_dumped_as_json() -> None:
	out = io.StringIO()
	argument_list = ["main.py", "song.mp3", "weights"]
	main.main(argument_list, out, backend(pcm(1), Loaded(), cuda=False))
	assert set(json.loads(out.getvalue())) == {"Rock---Punk", "Electronic---House"}


def test_a_wrong_argument_count_exits_with_the_usage() -> None:
	argument_list = ["main.py", "song.mp3"]
	fake = backend(b"", Loaded(), cuda=False)
	with pytest.raises(SystemExit) as exit_info:
		main.main(argument_list, io.StringIO(), fake)
	assert exit_info.value.code == "usage: main.py <audio> <weights_dir>"


def test_the_script_exits_with_the_usage_on_a_wrong_argument_count(
	monkeypatch: pytest.MonkeyPatch,
) -> None:
	path = str(Path(main.__file__))
	monkeypatch.setattr(sys, "argv", [path])
	with pytest.raises(SystemExit) as exit_info:
		runpy.run_path(path, run_name="__main__")
	assert exit_info.value.code == f"usage: {path} <audio> <weights_dir>"
