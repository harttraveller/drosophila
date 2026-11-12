from drosophila.util import cli


class drosophila:
    @staticmethod
    def download(directory: str | None = None, overwrite: bool = False) -> None: ...


app = cli.build(drosophila)
