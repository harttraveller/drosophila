from pathlib import Path

LOCAL_DIRECTORY = Path.home() / ".drosophila"
if not LOCAL_DIRECTORY.exists():
    LOCAL_DIRECTORY.mkdir()
