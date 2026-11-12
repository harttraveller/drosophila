from drosophila.util import cli


class drosophila:
    class brain:
        @staticmethod
        def download(overwrite: bool = False) -> None: ...


app = cli.build(drosophila)
