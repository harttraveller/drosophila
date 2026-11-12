from drosophila.util import cli


class drosophilia:
    class brain:
        @staticmethod
        def download(overwrite: bool = False) -> None: ...


app = cli.build(drosophilia)
