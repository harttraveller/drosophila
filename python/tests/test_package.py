"""Smoke tests: the package imports, the compiled module is linked to the core, the CLI starts."""

import subprocess
import sys
from pathlib import Path

import drosophila
from drosophila import rs


def test_compiled_module_reports_core_version() -> None:
    version = rs.core_version()
    assert version.count(".") == 2
    assert all(part.isdigit() for part in version.split("."))


def test_package_is_typed() -> None:
    assert drosophila.__file__ is not None
    from importlib.resources import files

    assert files("drosophila").joinpath("py.typed").is_file()


def test_cli_starts() -> None:
    script = Path(sys.executable).parent / "drosophila"
    result = subprocess.run(
        [str(script), "--help"],
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0
    assert "data" in result.stdout


def test_prototype_imports_and_describes_itself() -> None:
    from drosophila.prototype.core import Model
    from drosophila.prototype.registration import Fly

    assert Fly().describe()
    # The Strandbeest preset declares five additions to the plain model.
    additions = [e for e in Fly(Model.strandbeest()).engineered() if e.startswith("model:")]
    assert len(additions) == 5
