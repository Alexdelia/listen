import json
import subprocess
import sys
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from typing import Protocol, Self, TextIO

import numpy as np
import torch
from numpy.typing import NDArray
from transformers import AutoFeatureExtractor, AutoModelForAudioClassification

RATE = 16000
SPAN_SECOND = 90
WINDOW_SECOND = 30
WINDOW_COUNT = 3
ARGUMENT_COUNT = 3

Signal = NDArray[np.float32]
Runner = Callable[..., subprocess.CompletedProcess[bytes]]


class Feature(Protocol):
	def to(self, device: str) -> Mapping[str, torch.Tensor]: ...


class Extractor(Protocol):
	def __call__(
		self, clip_list: list[Signal], *, sampling_rate: int, return_tensors: str
	) -> Feature: ...


class Config(Protocol):
	@property
	def id2label(self) -> Mapping[int, str]: ...


class Output(Protocol):
	@property
	def logits(self) -> torch.Tensor: ...


class Classifier(Protocol):
	@property
	def config(self) -> Config: ...

	def to(self, device: str) -> Self: ...

	def eval(self) -> Self: ...

	def __call__(self, **inputs: torch.Tensor) -> Output: ...


@dataclass(frozen=True)
class Backend:
	run: Runner
	cuda: Callable[[], bool]
	extractor: Callable[..., Extractor]
	model: Callable[..., Classifier]


def ffmpeg_argument_list(audio: str) -> list[str]:
	return [
		"ffmpeg",
		"-v",
		"quiet",
		"-i",
		audio,
		"-ac",
		"1",
		"-ar",
		str(RATE),
		"-f",
		"f32le",
		"-",
	]


def decode(audio: str, run: Runner) -> Signal:
	pcm = run(ffmpeg_argument_list(audio), check=True, stdout=subprocess.PIPE).stdout
	return np.frombuffer(pcm, dtype=np.float32)


def middle(signal: Signal, length: int) -> Signal:
	start = max(0, (len(signal) - length) // 2)
	return signal[start : start + length]


def windows(signal: Signal) -> list[Signal]:
	length = WINDOW_SECOND * RATE
	if len(signal) <= length:
		return [signal]
	start_list = np.linspace(0, len(signal) - length, WINDOW_COUNT).astype(int)
	return [signal[start : start + length] for start in start_list]


def mean_sigmoid(logits: torch.Tensor) -> list[float]:
	mean = torch.sigmoid(logits).mean(0).cpu().tolist()
	return [float(probability) for probability in mean]


def labelled(
	probability_list: list[float], id2label: Mapping[int, str]
) -> dict[str, float]:
	return {id2label[index]: p for index, p in enumerate(probability_list)}


def device(backend: Backend) -> str:
	return "cuda" if backend.cuda() else "cpu"


def scores(audio: str, weights: str, backend: Backend) -> dict[str, float]:
	target = device(backend)
	extractor = backend.extractor(weights, trust_remote_code=True)
	model = backend.model(weights, trust_remote_code=True).to(target).eval()
	clip_list = windows(middle(decode(audio, backend.run), SPAN_SECOND * RATE))
	if not clip_list[0].size:
		sys.exit(f"no audio decoded from {audio}")
	inputs = extractor(clip_list, sampling_rate=RATE, return_tensors="pt").to(target)
	with torch.no_grad():
		probability_list = mean_sigmoid(model(**inputs).logits)
	return labelled(probability_list, model.config.id2label)


def main(argument_list: Sequence[str], out: TextIO, backend: Backend) -> None:
	if len(argument_list) != ARGUMENT_COUNT:
		sys.exit(f"usage: {argument_list[0]} <audio> <weights_dir>")
	json.dump(scores(argument_list[1], argument_list[2], backend), out)


if __name__ == "__main__":
	main(
		sys.argv,
		sys.stdout,
		Backend(
			run=subprocess.run,
			cuda=torch.cuda.is_available,
			extractor=AutoFeatureExtractor.from_pretrained,
			model=AutoModelForAudioClassification.from_pretrained,
		),
	)
