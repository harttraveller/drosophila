# 2026-11-12: applied review fixes to drosophila/util/web.py

Follow-up to `2026-11-12-review-util-web.md`. All six findings fixed.

- `download` / `read` share a `_stream` helper that calls `raise_for_status()` before yielding any bytes.
- `download` writes to `<target>.part` and `os.replace`s it on success; the partial file is removed on any failure.
- No pre-flight size request. The progress total comes from the GET's own `content-length`, and is `None` (plain byte counter) when the header is absent or the body is compressed.
- Removed `estimate_content_length`, `get_resource_size` and `ResourceSizeEstimationFailed` (no callers outside the module).
- `accepts_bytes_range` streams, so it no longer reads the body when the server ignores `Range`.
- `read_chunk` raises `UnexpectedStatusCode` instead of asserting.
- Default `chunk_size` raised from 1 KiB to 64 KiB (`DEFAULT_CHUNK_SIZE`); tqdm `unit_divisor` fixed at 1024.

Verified with a throwaway smoke test against a local HTTP server (ok, 404, HEAD rejected, no content-length, gzip, truncated body, range honoured / ignored), plus `ruff check` and `pyright`, all clean. No test was added to the repo; there is no test suite yet.
