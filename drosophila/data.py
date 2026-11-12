import os
from dataclasses import dataclass
from functools import cached_property
from pathlib import Path
from typing import ClassVar
from urllib.parse import urlsplit

from drosophila import user
from drosophila.util import web

MALE_CNS_BASE_URL = "https://storage.googleapis.com/flyem-male-cns/v1.0/connectome-data/flat-connectome/"
FLYWIRE_VALIDATION_BASE_URL = "https://raw.githubusercontent.com/philshiu/Drosophila_brain_model/91bdd1e7dcf193f3e7ca5a8933497fcef63b7960/"


@dataclass(kw_only=True)
class Dataset:
    directory: ClassVar[Path] = user.cache
    url: str

    @cached_property
    def name(self) -> str:
        return urlsplit(self.url).path.split("/")[-1]

    @cached_property
    def path(self) -> Path:
        return self.directory / self.name

    @property
    def downloaded(self) -> bool:
        return self.path.exists()

    @property
    def size(self) -> int:
        return os.stat(self.path).st_size

    def download(self, overwrite: bool = False, show_progress: bool = False) -> None:
        self.directory.mkdir(exist_ok=True, parents=True)
        web.download(self.url, self.path, overwrite, show_progress)

    def delete(self) -> bool:
        if not self.path.exists():
            return False
        os.remove(self.path)
        return True


# Inheritance for future convenience methods like loading data


@dataclass
class Feather(Dataset): ...


@dataclass
class Parquet(Dataset): ...


@dataclass
class CSV(Dataset): ...


connectome_weights = Feather(
    url=MALE_CNS_BASE_URL + "connectome-weights-male-cns-v1.0-minconf-0.5.feather"
)

body_annotations = Feather(
    url=MALE_CNS_BASE_URL + "body-annotations-male-cns-v1.0-minconf-0.5.feather"
)

body_neurotransmitters = Feather(
    url=MALE_CNS_BASE_URL + "body-neurotransmitters-male-cns-v1.0.feather"
)

completeness_783 = CSV(url=FLYWIRE_VALIDATION_BASE_URL + "Completeness_783.csv")

connectivity_783 = Parquet(url=FLYWIRE_VALIDATION_BASE_URL + "Connectivity_783.parquet")

sets: list[Dataset] = [
    connectome_weights,
    body_annotations,
    body_neurotransmitters,
    completeness_783,
    connectivity_783,
]


def download(overwrite: bool = False, show_progress: bool = False) -> None:
    for dataset in sets:
        if dataset.downloaded and not overwrite:
            print(f"Already downloaded: {dataset.name}")
        else:
            dataset.download(overwrite, show_progress)


def delete(verbose: bool = False) -> None:
    for dataset in sets:
        result = dataset.delete()
        if verbose:
            if result:
                print(f"Deleted: '{dataset.name}'")
            else:
                print(f"Skipped (does not exist): '{dataset.name}'")
