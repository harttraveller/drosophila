import hashlib
import os
from dataclasses import dataclass
from functools import cached_property
from pathlib import Path
from typing import ClassVar
from urllib.parse import urlsplit

from drosophila import user
from drosophila.literal import DatasetGroup
from drosophila.util import web

MALE_CNS_BASE_URL = (
    "https://storage.googleapis.com/flyem-male-cns/v1.0/connectome-data/flat-connectome/"
)
FLYWIRE_VALIDATION_BASE_URL = "https://raw.githubusercontent.com/philshiu/Drosophila_brain_model/91bdd1e7dcf193f3e7ca5a8933497fcef63b7960/"


class VerificationError(Exception):
    """Raised when a downloaded file does not match its pinned SHA-256."""

    def __init__(self, name: str, *args: object) -> None:
        self.msg = f"Hash of file '{name}' did not match known checksum."

        super().__init__(self.msg, *args)


@dataclass(kw_only=True)
class Dataset:
    directory: ClassVar[Path] = user.cache
    url: str
    group: DatasetGroup
    sha256: str | None = None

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

    @property
    def verified(self) -> bool | None:
        """
        Whether the file on disk matches the pinned SHA-256.

        None means there is nothing to judge: the file is not downloaded,
        or the dataset has no pinned hash. Compare with `is False` to
        detect a failed check, since None is also falsy.
        """
        if not self.downloaded or self.sha256 is None:
            return None
        with open(self.path, "rb") as file:
            return hashlib.file_digest(file, "sha256").hexdigest() == self.sha256

    def download(self, overwrite: bool = False, show_progress: bool = False) -> None:
        """
        Download the file, then check it against the pinned SHA-256, if any.

        Raises:
            VerificationError: Raised if the downloaded file does not match.
                The file is deleted first, so a bad file is never left in place.
        """
        self.directory.mkdir(exist_ok=True, parents=True)
        web.download(self.url, self.path, overwrite, show_progress)
        if self.verified is False:
            self.delete()
            raise VerificationError(self.name)

    def delete(self) -> bool:
        if not self.downloaded:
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
    url=MALE_CNS_BASE_URL + "connectome-weights-male-cns-v1.0-minconf-0.5.feather",
    group="malecns",
    sha256="e35da783d1c686b2b58b3b87cd6a403ae43bfcfba8bff28e08ef752c1a56afc1",
)

body_annotations = Feather(
    url=MALE_CNS_BASE_URL + "body-annotations-male-cns-v1.0-minconf-0.5.feather",
    group="malecns",
    sha256="2177e246113e4cfbf1e7772ec37c6da1955ff22e8063d0b1f833101f99a9a3b2",
)

body_neurotransmitters = Feather(
    url=MALE_CNS_BASE_URL + "body-neurotransmitters-male-cns-v1.0.feather",
    group="malecns",
    sha256="95c9289220663abeb3409f3ad9e5a7f8a53f8093f5139d15502cd08da8879621",
)

completeness_783 = CSV(
    url=FLYWIRE_VALIDATION_BASE_URL + "Completeness_783.csv",
    group="flywire",
    sha256="bbb847a4cc2caaa7a16349722d220c087317b946d148d4d592d94d250617a311",
)

connectivity_783 = Parquet(
    url=FLYWIRE_VALIDATION_BASE_URL + "Connectivity_783.parquet",
    group="flywire",
    sha256="efeb23fb99098e9c390f6869969b2a121a2ee92c833cfc45ecb2c1d8e1af0347",
)

# Shiu's published result files are for FlyWire v630, so validation needs it too.
completeness_630 = CSV(
    url=FLYWIRE_VALIDATION_BASE_URL + "2023_03_23_completeness_630_final.csv",
    group="flywire",
    sha256="e6b71e17671a9bdb05f55e4bc6774640a1418cb7a05125e0fc994ad40f9bfdfb",
)

connectivity_630 = Parquet(
    url=FLYWIRE_VALIDATION_BASE_URL + "2023_03_23_connectivity_630_final.parquet",
    group="flywire",
    sha256="94db8c650533bc36ffa3223f2e62325d5648b8d6bd31c3a4e1c804628c7557b3",
)

sets: list[Dataset] = [
    connectome_weights,
    body_annotations,
    body_neurotransmitters,
    completeness_783,
    connectivity_783,
    completeness_630,
    connectivity_630,
]


def download(overwrite: bool = False, show_progress: bool = False, flywire: bool = False) -> None:
    """
    Download the source files, skipping those already present and intact.

    Args:
        overwrite (bool): Whether to download files that are already present.
        show_progress (bool): Whether to show a progress bar per file.
        flywire (bool): Whether to also fetch the FlyWire files. They are only
            needed to validate the kernel against published results, not to
            simulate the MaleCNS brain.
    """
    for dataset in sets:
        if dataset.group == "flywire" and not flywire:
            continue
        if overwrite or not dataset.downloaded:
            dataset.download(overwrite, show_progress)
        elif dataset.verified is not False:
            print(f"Already downloaded: {dataset.name}")
        else:
            print(f"Failed verification, downloading again: {dataset.name}")
            dataset.download(overwrite=True, show_progress=show_progress)


def delete(verbose: bool = False) -> None:
    for dataset in sets:
        result = dataset.delete()
        if verbose:
            if result:
                print(f"Deleted: '{dataset.name}'")
            else:
                print(f"Skipped (does not exist): '{dataset.name}'")
