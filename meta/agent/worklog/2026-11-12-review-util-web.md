# 2026-11-12: review of drosophila/util/web.py

Read-only review requested by the developer. No code changed, nothing executed.

Findings reported, most severe first:

1. `download` / `read` never check the response status, so an error page (404, 500) is saved or returned as if it were the resource.
2. `download` truncates the target before the request succeeds and leaves a partial file on failure.
3. `get_resource_size` is a hard prerequisite for downloading even though the size only feeds the progress bar; a server that rejects HEAD makes the download fail.
4. `estimate_content_length` binary search cannot work: the upper bound doubles at most once (cap 2 MiB) and 10 requests cannot narrow a 1 MiB range to one byte. It only succeeds through the `Content-Range` shortcut, which crashes on `bytes 0-0/*`.
5. `accepts_bytes_range` downloads the full body into memory when the server ignores `Range`.
6. `read_chunk` validates with `assert`; minor cleanups (redundant `BytesIO`, `file.close()`, `unit_divisor`, 1 KiB chunk size, placeholder docstring).

Suggested direction: take the size from the streaming GET's own `content-length`, pass `total=None` to tqdm when absent, and delete the estimation path.
