import os
from collections.abc import Iterator
from pathlib import Path
from urllib.parse import urlsplit

import httpx2 as httpx
from tqdm import tqdm

DEFAULT_CHUNK_SIZE = 1 << 16


class UnexpectedStatusCode(Exception):
    def __init__(self, code: int, *args: object) -> None:
        super().__init__(str(code), *args)


def accepts_bytes_range(url: str) -> bool:
    """
    Check if a server accepts a byte range header,
    which allows fetching the response in chunks.

    Args:
        url (str): The URL to check.

    Returns:
        bool: True if byte range accepted else False.
    """
    # Streamed so that a server which ignores the range header
    # does not make us read the whole resource just to say no.
    with httpx.stream(
        "GET",
        url,
        follow_redirects=True,
        headers={"Range": "bytes=0-0"},
    ) as response:
        response.raise_for_status()
        return response.status_code == 206


def read_chunk(url: str, start: int, end: int) -> bytes:
    """
    Read a chunk/range of bytes from the resource at the url.

    Args:
        url (str): The url for the resource.
        start (int): The index of the first byte to read.
        end (int): The index of the last byte to read (inclusive).

    Raises:
        UnexpectedStatusCode: Raised if the server did not honor the
            byte range, i.e. responded with anything other than 206.

    Returns:
        bytes: The requested bytes.
    """
    headers = {"Range": f"bytes={start}-{end}"}
    with httpx.stream("GET", url, headers=headers, follow_redirects=True) as response:
        response.raise_for_status()
        if response.status_code != 206:
            raise UnexpectedStatusCode(response.status_code)
        return response.read()


def get_content_length(url: str) -> int:
    """
    Get the size of the resource at the url in bytes
    (the content-length header).

    Args:
        url (str): The url of the resource.

    Raises:
        KeyError: If not 'content-length' header in response.

    Returns:
        int: The size of the resource in bytes.
    """
    response = httpx.head(url, follow_redirects=True)
    response.raise_for_status()
    if "content-length" not in response.headers:
        raise KeyError("'content-length' header not in response.")
    return int(response.headers["content-length"])


def _progress_total(response: httpx.Response) -> int | None:
    """
    The number of bytes the response body will decode to, if known.

    When the body is compressed the content-length header counts the
    compressed bytes, which is not what we iterate over, so it is ignored.
    """
    if "content-encoding" in response.headers:
        return None
    value = response.headers.get("content-length", "")
    return int(value) if value.isdigit() else None


def _get_desc(url: str) -> str:
    path = urlsplit(url).path
    if "/" in path and len(path) > 1:
        return path.split("/")[-1]
    return url


def _stream(url: str, show_progress: bool, chunk_size: int) -> Iterator[bytes]:
    """
    Stream the resource at the url in chunks, raising on an error status.
    """
    with httpx.stream("GET", url, follow_redirects=True) as response:
        response.raise_for_status()
        with tqdm(
            total=_progress_total(response),
            unit_scale=True,
            unit="B",
            unit_divisor=1024,
            disable=not show_progress,
            desc=_get_desc(url),
        ) as bar:
            for chunk in response.iter_bytes(chunk_size):
                yield chunk
                bar.update(len(chunk))


def download(
    source_url: str,
    target_path: str | Path,
    overwrite: bool = False,
    show_progress: bool = False,
    chunk_size: int = DEFAULT_CHUNK_SIZE,
) -> None:
    """
    Download a resource at a url.

    The data is written to a temporary '.part' file next to the target and
    moved into place once complete, so a failed download never leaves a
    partial file at the target path or clobbers an existing one.

    Args:
        source_url (str): The url of the resource.
        target_path (str | Path): The file to download to.
        overwrite (bool): Whether to overwrite an existing file with the same name.
        show_progress (bool): Whether to show a progress bar.
        chunk_size (int): The size of the individual chunks to stream.

    Raises:
        FileExistsError: Raised if file already exists at target path.
        httpx.HTTPStatusError: Raised if the server responds with an error status.
    """
    target_path = Path(target_path)
    if target_path.exists() and not overwrite:
        raise FileExistsError(str(target_path))
    partial_path = target_path.with_name(target_path.name + ".part")
    try:
        with open(partial_path, "wb") as file:
            file.writelines(_stream(source_url, show_progress, chunk_size))
        os.replace(partial_path, target_path)
    except BaseException:
        partial_path.unlink(missing_ok=True)
        raise


def read(
    source_url: str,
    show_progress: bool = False,
    chunk_size: int = DEFAULT_CHUNK_SIZE,
) -> bytes:
    """
    Read a resource from the web.

    Args:
        source_url (str): The url of the resource.
        show_progress (bool): Whether to show a progress bar.
        chunk_size (int): The size of the individual chunks to stream.

    Raises:
        httpx.HTTPStatusError: Raised if the server responds with an error status.

    Returns:
        bytes: The resource data.
    """
    return b"".join(_stream(source_url, show_progress, chunk_size))
