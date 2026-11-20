"""Fetch what a plain fetch can get for the sources of the index: `uv run intake`.

For each source of `vault/source/index.md` whose box is not ticked, unattended:

- the article's full text as JATS XML from Europe PMC, where it is in the open set, and its
  transcription (`uv run transcribe jats`); failing that a PDF from a publisher that serves one
  to a plain fetch, and its transcription (`uv run transcribe pdf`);
- the journal's PDF where one is served (Nature, eLife, PLoS, Frontiers, arXiv);
- Europe PMC's archive of the article's figures and supplementary files;
- the data and code its availability statement and the index name: a repository is cloned, a
  deposit at Zenodo, figshare or a Dataverse is fetched and checked against the record's sums,
  up to a size.

Then it writes the source's note with what was fetched and what its checks said, ticks the box
in the index if nothing is still wanted, and otherwise writes under the heading what is: the
list a person works from.

Nothing fetched is run. An archive is unpacked only after its names are checked. A site that
refuses a plain fetch is not worked around: what it holds is written down as still wanted.
"""

import argparse
import datetime
import gzip
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import threading
import unicodedata
import zipfile
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast
from urllib.parse import quote, urlparse
from xml.etree.ElementTree import Element, ParseError

from defusedxml.ElementTree import fromstring

AGENT = "literature-fetch/0.1"
EPMC = "https://www.ebi.ac.uk/europepmc/webservices/rest"
# PubMed Central's public data set, one folder for each version of an article. It holds the
# text of articles NCBI's E-utilities will not hand out, and the files of the open ones.
BUCKET = "https://pmc-oa-opendata.s3.amazonaws.com"
GB = 1024**3
FIGURE = {".jpg", ".jpeg", ".gif", ".png", ".tif", ".tiff", ".svg"}
XLINK = "{http://www.w3.org/1999/xlink}href"
AVAILABILITY = re.compile(
    r"availab|accession|data deposit|code and data|data and code|data access|resource sharing",
    re.IGNORECASE,
)
URL = re.compile(r"https?://[^\s<>\"')\]`]+|\b10\.\d{4,9}/[^\s<>\"')\],;`]+")
# A file an address names outright, by how its name ends.
DATA_FILE = re.compile(
    r"\.(?:tar\.gz|tgz|zip|csv|tsv|h5|hdf5|mat|npy|json|feather|parquet|nwb|xlsx?)$", re.IGNORECASE
)
PLOS = {
    "pbio": "plosbiology", "pone": "plosone", "pcbi": "ploscompbiol", "pgen": "plosgenetics",
}  # fmt: skip

DOI_SITES = {
    "10.1016": "cell.com and sciencedirect.com (Elsevier)", "10.1242": "journals.biologists.com",
    "10.1523": "jneurosci.org", "10.1073": "pnas.org", "10.1038": "nature.com",
    "10.1126": "science.org", "10.1098": "royalsocietypublishing.org",
    "10.1002": "onlinelibrary.wiley.com", "10.1111": "onlinelibrary.wiley.com",
    "10.1152": "journals.physiology.org", "10.1007": "link.springer.com",
    "10.1101": "biorxiv.org", "10.64898": "biorxiv.org", "10.7554": "elifesciences.org",
    "10.1146": "annualreviews.org",
}  # fmt: skip

JATS_HEAD = (
    b'<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE article PUBLIC "-//NLM//DTD JATS (Z39.96) '
    b'Journal Archiving and Interchange DTD v1.3 20210610//EN" "JATS-archivearticle1-3-mathml3.dtd">\n'
)
# Below these a fetched copy is not taken for an article: a PDF's size, and the length of the
# text transcribed from it. A whole article of two pages has some 10,000 characters.
THIN_PDF = 150 * 1024
THIN_TEXT = 6000
Json = dict[str, object]
# What can go wrong in one source's fetch without it being a fault of the program's own.
FAILURES = (
    OSError, ValueError, KeyError, IndexError, TypeError, AttributeError,
    subprocess.SubprocessError, zipfile.BadZipFile,
)  # fmt: skip


@dataclass
class Entry:
    """One heading of the index."""

    name: str
    mark: str
    folder: str
    kind: str
    grade: str
    doi: str
    link: str
    pmcid: str
    extra: list[str]
    """Addresses the index gives for the source's data and code."""


@dataclass
class Result:
    """What was done for one source, as it is written in its note."""

    entry: Entry
    article: list[str] = field(default_factory=list[str])
    paper: list[str] = field(default_factory=list[str])
    supplementary: list[str] = field(default_factory=list[str])
    statement: str = ""
    links: list[str] = field(default_factory=list[str])
    wanted: list[str] = field(default_factory=list[str])
    has_text: bool = False
    has_figures: bool = False


class Budget:
    """How much data may still be fetched in this run, shared by the workers."""

    def __init__(self, total: int, each: int) -> None:
        self.left = total
        self.each = each
        self.lock = threading.Lock()

    def take(self, size: int) -> str:
        """Empty if `size` bytes may be fetched (and are then counted); else why not."""
        with self.lock:
            if size > self.each:
                return f"over the limit of {self.each // GB} GB for one deposit"
            if size > self.left:
                return "over what was left of the limit for the whole run"
            self.left -= size
            return ""


def curl(
    url: str, out: Path | None = None, limit: int = 0, seconds: int = 900
) -> tuple[int, bytes]:
    """Fetch a URL. The HTTP status (0 if it failed) and, without `out`, the body."""
    command = ["curl", "-sL", "-A", AGENT, "--max-time", str(seconds), "-w", "\n%{http_code}"]
    if limit:
        command += ["--max-filesize", str(limit)]
    if out is not None:
        out.parent.mkdir(parents=True, exist_ok=True)
        partial = out.with_name(out.name + ".part")
        done = subprocess.run([*command, "-o", str(partial), url], capture_output=True, check=False)
        status = int(done.stdout.split(b"\n")[-1] or 0) if done.returncode == 0 else 0
        if status == 200 and partial.is_file():
            partial.replace(out)
        else:
            partial.unlink(missing_ok=True)
        return status, b""
    done = subprocess.run([*command, url], capture_output=True, check=False)
    if done.returncode != 0:
        return 0, b""
    body, _, status = done.stdout.rpartition(b"\n")
    return int(status or 0), body


def api(url: str) -> Json:
    """A JSON answer, or an empty one."""
    status, body = curl(url, seconds=120)
    if status != 200:
        return {}
    try:
        loaded = json.loads(body)
    except ValueError:
        return {}
    return cast(Json, loaded) if isinstance(loaded, dict) else {"items": loaded}


def entries(index: str) -> list[Entry]:
    """Every source of the index, in its order."""
    found: list[Entry] = []
    for block in re.split(r"\n(?=#### \[.\] )", index)[1:]:
        head = re.match(r"#### \[(.)\] (.+)", block)
        body = re.split(r"\n#{2,3} ", block)[0]
        folder = re.search(r"\*\*Folder:\*\* `([^`]+)`", body)
        link = re.search(r"\*\*Link:\*\* (.*)", body)
        graded = re.search(r"^- ([ABC]) · (\w+)", body, re.MULTILINE)
        if head is None or folder is None:
            continue
        line = link.group(1) if link else ""
        doi = re.search(r"\(https://doi\.org/([^)\s]+)\)", line)
        address = re.search(r"\]\((https?://[^)\s]+)\)", line)
        pmcid = re.search(r"PMC\d+", line)
        extra: list[str] = []
        for more in re.finditer(r"\*\*(?:Data and code|Also fetch[^*]*):\*\* (.*)", body):
            extra += [found_url.rstrip(".,;") for found_url in URL.findall(more.group(1))]
        found.append(
            Entry(
                name=head.group(2).strip(),
                mark=head.group(1),
                folder=folder.group(1).strip("/"),
                kind=graded.group(2) if graded else "",
                grade=graded.group(1) if graded else "",
                doi=doi.group(1) if doi else "",
                link=address.group(1) if address else "",
                pmcid=pmcid.group(0) if pmcid else "",
                extra=list(dict.fromkeys(extra)),
            )
        )
    return found


def note_name(name: str) -> str:
    """The name of a source's note: as it is cited, in plain letters a keyboard has."""
    plain = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode()
    return re.sub(r"\s+", " ", re.sub(r"[,:/\\|#^\[\]]", " ", plain)).strip()


def pdf_addresses(doi: str, link: str) -> list[str]:
    """Where a publisher that serves a plain fetch would have the article's PDF."""
    prefix, _, rest = doi.partition("/")
    arxiv = re.search(r"arxiv\.org/abs/([\w.]+)", link) or re.match(
        r"arXiv\.([\w.]+)$", rest, re.IGNORECASE
    )
    if arxiv:
        return [f"https://arxiv.org/pdf/{arxiv.group(1)}"]
    if not doi and urlparse(link).path.lower().endswith(".pdf"):
        return [link]  # the entry's own link is the PDF
    if prefix == "10.1038":
        return [f"https://www.nature.com/articles/{rest}.pdf"]
    if prefix == "10.7554":
        number = re.match(r"eLife\.(\d+)", rest, re.IGNORECASE)
        if number:
            n = number.group(1).zfill(5)
            return [
                f"https://cdn.elifesciences.org/articles/{n}/elife-{n}-v{v}.pdf" for v in (3, 2, 1)
            ]
    if prefix == "10.1371":
        journal = PLOS.get(rest.split(".")[1] if "." in rest else "")
        if journal:
            return [f"https://journals.plos.org/{journal}/article/file?id={doi}&type=printable"]
    if prefix == "10.3389":
        return [f"https://www.frontiersin.org/articles/{doi}/pdf"]
    if prefix == "10.1186":
        return [f"https://link.springer.com/content/pdf/{doi}.pdf"]
    return []


def by_product(file: Path) -> bool:
    """Whether a file was made by transcribing the document beside it."""
    if any(part.endswith(("_artifacts", "_pages")) for part in file.parts) or file.name.endswith((
        ".report.txt",
        ".settled.txt",
    )):
        return True
    return file.suffix == ".md" and any(
        file.with_suffix(suffix).is_file() for suffix in (".pdf", ".docx", ".doc")
    )


def central_files(pmcid: str) -> dict[str, int]:
    """The files PubMed Central's public data set holds for the newest version of an article,
    each with its size."""
    status, body = curl(f"{BUCKET}/?list-type=2&prefix={pmcid}.&max-keys=1000", seconds=120)
    if status != 200:
        return {}
    found = re.findall(r"<Key>([^<]+)</Key>.*?<Size>(\d+)</Size>", body.decode("utf-8", "replace"))
    versions = [int(v) for key, _ in found for v in re.findall(rf"^{pmcid}\.(\d+)/", key)]
    if not versions:
        return {}
    newest = f"{pmcid}.{max(versions)}/"
    return {key: int(size) for key, size in found if key.startswith(newest)}


def clean_link(link: str) -> str:
    """An address as a text gives it, without what ran into it: a bullet and the next
    sentence, a full stop and the next word."""
    link = link.split("\u2022", maxsplit=1)[0].replace("\\", "").rstrip(".,;:")
    return re.sub(r"\.[A-Z][a-z]+$", "", link)


def safe_unzip(archive: Path, into: Path, limit: int) -> list[tuple[str, int]]:
    """Unpack a zip whose names stay inside `into`. The files written: (name, size)."""
    written: list[tuple[str, int]] = []
    with zipfile.ZipFile(archive) as opened:
        members = [m for m in opened.infolist() if not m.is_dir()]
        if sum(m.file_size for m in members) > limit:
            raise ValueError("unpacks to more than the limit")
        for member in members:
            name = member.filename
            if name.startswith(("/", "\\")) or ".." in Path(name).parts or ":" in name:
                raise ValueError(f"a name that leaves the folder: {name}")
        for member in members:
            target = into / member.filename
            target.parent.mkdir(parents=True, exist_ok=True)
            with opened.open(member) as source, target.open("wb") as out:
                shutil.copyfileobj(source, out)
            written.append((member.filename, member.file_size))
    return written


def _text(element: Element) -> str:
    return re.sub(r"\s+", " ", "".join(element.itertext())).strip()


def statement_and_links(xml: bytes) -> tuple[str, list[str], list[str]]:
    """The availability statement of a JATS article, the addresses in it, and the names of
    the supplementary files the article lists."""
    try:
        root = fromstring(xml)
    except (ParseError, ValueError):  # a file that is not XML has no statement
        return "", [], []
    parts: list[str] = []
    links: list[str] = []
    for element in root.iter():
        tag = element.tag.split("}")[-1]
        if tag not in {"sec", "notes", "fn", "custom-meta", "p"}:
            continue
        title = element.find("title")
        heading = _text(title) if title is not None else ""
        kind = (
            element.get("sec-type", "") + element.get("notes-type", "") + element.get("fn-type", "")
        )
        named = bool(AVAILABILITY.search(kind)) or (
            tag in {"sec", "notes"} and len(heading) < 80 and bool(AVAILABILITY.search(heading))
        )
        if not named:
            continue
        text = _text(element)
        if text and not any(text in part or part in text for part in parts):
            parts.append(text)
            for inner in element.iter():
                href = inner.get(XLINK)
                if href and href.startswith("http"):
                    links.append(href)
            links += URL.findall(text)
    files: list[str] = []
    for element in root.iter():
        if element.tag.split("}")[-1] == "supplementary-material":
            for inner in element.iter():
                href = inner.get(XLINK)
                if href and not href.startswith("http"):
                    files.append(Path(href).name)
    cleaned = [c for c in map(clean_link, links) if "." in c]
    return " ".join(parts)[:3000], list(dict.fromkeys(cleaned)), list(dict.fromkeys(files))


def markdown_links(markdown: str) -> tuple[str, list[str]]:
    """The same from a transcription of a PDF: the paragraphs under an availability heading."""
    parts: list[str] = []
    for block in re.split(r"\n(?=#{1,6} )", markdown):
        heading = block.split("\n", 1)[0]
        if AVAILABILITY.search(heading) and len(heading) < 90:
            parts.append(re.sub(r"\s+", " ", block.split("\n", 1)[-1]).strip())
    text = " ".join(parts)[:3000]
    return text, list(dict.fromkeys(c for c in map(clean_link, URL.findall(text)) if "." in c))


def _md5(path: Path) -> str:
    digest = hashlib.md5()
    with path.open("rb") as opened:
        for chunk in iter(lambda: opened.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _files(into: Path, files: list[tuple[str, int, str, str]], budget: Budget) -> str:
    """Fetch a deposit's files (name, size, md5, address) and say what happened."""
    total = sum(size for _, size, _, _ in files)
    if not files:
        return "the record lists no file"
    why = budget.take(total)
    if why:
        return f"not fetched: {len(files)} files, {total / GB:.1f} GB, {why}"
    bad: list[str] = []
    for name, size, md5, address in files:
        target = into / Path(name).name
        if not (target.is_file() and target.stat().st_size == size):
            curl(address, target, limit=size + 1024, seconds=6 * 3600)
        if not target.is_file() or target.stat().st_size != size or (md5 and _md5(target) != md5):
            bad.append(name)
    where = f"`data/{into.name}/`"
    if bad:
        return f"{len(files) - len(bad)} of {len(files)} files in {where}; failed: {', '.join(bad[:6])}"
    checked = (
        "each with the record's md5" if all(md5 for _, _, md5, _ in files) else "sizes as recorded"
    )
    return f"fetched into {where}: {len(files)} files, {total / 1024**2:,.0f} MB, {checked}"


def osf_files(node: str) -> list[tuple[str, int, str, str]]:
    """The files of an OSF project's own storage (name, size, md5, address), folders and all.
    The files of its components are not among them."""
    files: list[tuple[str, int, str, str]] = []
    for kind in ("nodes", "registrations"):
        waiting = [f"https://api.osf.io/v2/{kind}/{node}/files/osfstorage/"]
        while waiting and len(files) < 5000:
            page = api(waiting.pop())
            for item in cast(list[Json], page.get("data") or []):
                known = cast(Json, item.get("attributes") or {})
                links = cast(Json, item.get("links") or {})
                if known.get("kind") == "folder":
                    inner = cast(
                        Json, cast(Json, item.get("relationships") or {}).get("files") or {}
                    )
                    href = cast(Json, cast(Json, inner.get("links") or {}).get("related") or {})
                    if href.get("href"):
                        waiting.append(str(href["href"]))
                elif links.get("download"):
                    hashes = cast(Json, cast(Json, known.get("extra") or {}).get("hashes") or {})
                    name = str(known.get("materialized_path") or known.get("name")).strip("/")
                    files.append((
                        name.replace("/", "__"),
                        int(cast(int, known.get("size") or 0)),
                        str(hashes.get("md5") or ""),
                        str(links["download"]),
                    ))
            following = cast(Json, page.get("links") or {}).get("next")
            if following:
                waiting.append(str(following))
        if files:
            break
    return files


def fetch_link(url: str, folder: Path, budget: Budget) -> tuple[str, bool]:
    """Fetch what an address leads to, if it is a kind this knows. What happened, and whether
    a person is still needed for it."""
    lower = url.lower()
    github = re.search(r"(?:github|gitlab)\.com/([\w.-]+)/([\w.-]+)", url)
    zenodo = re.search(r"zenodo\.(\d+)|zenodo\.org/records?/(\d+)", lower)
    figshare = re.search(
        r"(?:figshare|janelia)\.(\d{6,})|figshare\.com/articles/[^\s]*?/(\d{6,})", lower
    )
    dataverse = re.search(r"(10\.7910/dvn/\w+|10\.17617/3\.\w+)", lower)
    if github and github.group(1) not in {"orgs", "topics", "features"}:
        host = "gitlab" if "gitlab.com" in lower else "github"
        owner, name = github.group(1), github.group(2).removesuffix(".git").rstrip(".")
        target = folder / "repo" / name
        if not (target / ".git").is_dir():
            done = subprocess.run(
                ["git", "-c", "protocol.file.allow=never", "clone", "--depth", "1", "--no-tags",
                 f"https://{host}.com/{owner}/{name}.git", str(target)],
                capture_output=True, check=False, timeout=3 * 3600,
                env={**os.environ, "GIT_TERMINAL_PROMPT": "0", "GIT_LFS_SKIP_SMUDGE": "1"},
            )  # fmt: skip
            if done.returncode != 0:
                shutil.rmtree(target, ignore_errors=True)
                return (
                    f"not cloned (it may be private or gone): https://{host}.com/{owner}/{name}",
                    True,
                )
        head = subprocess.run(
            ["git", "-C", str(target), "log", "-1", "--format=%H (%cs)"],
            capture_output=True, text=True, check=False,
        )  # fmt: skip
        size = sum(f.stat().st_size for f in target.rglob("*") if f.is_file()) / 1024**2
        licence = next(
            (f.name for f in target.iterdir() if f.name.upper().startswith(("LICEN", "COPYING"))),
            "",
        )
        stated = f"licence file `{licence}`" if licence else "no licence file"
        return (
            f"cloned into `repo/{name}/` at {head.stdout.strip()}, {size:,.0f} MB, {stated}. Not run.",
            False,
        )
    if zenodo:
        record = api(f"https://zenodo.org/api/records/{zenodo.group(1) or zenodo.group(2)}")
        listed = cast(list[Json], record.get("files") or [])
        files = [
            (str(f.get("key")), int(cast(int, f.get("size") or 0)),
             str(f.get("checksum") or "").removeprefix("md5:"),
             str(cast(Json, f.get("links") or {}).get("self") or ""))
            for f in listed
        ]  # fmt: skip
        if not record:
            return "the Zenodo record did not answer", True
        said = _files(folder / "data" / f"zenodo-{record.get('id')}", files, budget)
        return f"Zenodo record {record.get('id')}: {said}", not said.startswith("fetched")
    if figshare:
        article = api(
            f"https://api.figshare.com/v2/articles/{figshare.group(1) or figshare.group(2)}"
        )
        listed = cast(list[Json], article.get("files") or [])
        files = [
            (str(f.get("name")), int(cast(int, f.get("size") or 0)),
             str(f.get("computed_md5") or f.get("supplied_md5") or ""), str(f.get("download_url") or ""))
            for f in listed
        ]  # fmt: skip
        if not article:
            return "the figshare record did not answer (a collection, or gone)", True
        elsewhere = [str(f.get("download_url")) for f in listed if f.get("is_link_only")]
        if elsewhere:
            return (
                f"the figshare record only points elsewhere ({', '.join(elsewhere)}): by hand",
                True,
            )
        said = _files(folder / "data" / f"figshare-{article.get('id')}", files, budget)
        return f"figshare record {article.get('id')}: {said}", not said.startswith("fetched")
    if dataverse:
        host = "edmond.mpg.de" if "10.17617" in lower else "dataverse.harvard.edu"
        doi = dataverse.group(1).upper().replace("DVN", "DVN")
        answer = api(f"https://{host}/api/datasets/:persistentId/?persistentId=doi:{doi}")
        data = cast(Json, answer.get("data") or {})
        latest = cast(Json, data.get("latestVersion") or {})
        listed = cast(list[Json], latest.get("files") or [])
        files: list[tuple[str, int, str, str]] = []
        for item in listed:
            f = cast(Json, item.get("dataFile") or {})
            address = f"https://{host}/api/access/datafile/{f.get('id')}?format=original"
            files.append((
                str(f.get("filename")),
                int(cast(int, f.get("originalFileSize") or f.get("filesize") or 0)),
                "",
                address,
            ))
        if not data:
            return "the Dataverse record did not answer", True
        said = _files(folder / "data" / f"dataverse-{doi.split('/')[-1].lower()}", files, budget)
        return f"Dataverse ({host}): {said}", not said.startswith("fetched")
    caltech = re.search(r"10\.22002/([\w-]+)", lower)
    if caltech:
        record = api(f"https://data.caltech.edu/api/records/{caltech.group(1)}")
        held = cast(dict[str, Json], cast(Json, record.get("files") or {}).get("entries") or {})
        files = [
            (name, int(cast(int, f.get("size") or 0)),
             str(f.get("checksum") or "").removeprefix("md5:"),
             str(cast(Json, f.get("links") or {}).get("content") or ""))
            for name, f in held.items()
        ]  # fmt: skip
        if not record:
            return "the CaltechDATA record did not answer", True
        said = _files(folder / "data" / f"caltech-{caltech.group(1)}", files, budget)
        return f"CaltechDATA record {caltech.group(1)}: {said}", not said.startswith("fetched")
    osf = re.search(r"osf\.io/(\w{5})\b", lower)
    if osf:
        files = osf_files(osf.group(1))
        if not files:
            return "not fetched: an OSF page that lists no file of its own: by hand", True
        said = _files(folder / "data" / f"osf-{osf.group(1)}", files, budget)
        return f"OSF project {osf.group(1)}: {said}", not said.startswith("fetched")
    path = urlparse(url).path
    if url.startswith("http") and DATA_FILE.search(path):
        # A file named outright. Google's storage has a public address beside the signed-in one.
        address = url.replace("//storage.cloud.google.com/", "//storage.googleapis.com/")
        head = subprocess.run(
            ["curl", "-sIL", "-A", AGENT, "--max-time", "120", address],
            capture_output=True, text=True, check=False,
        )  # fmt: skip
        lengths = re.findall(r"(?im)^content-length:\s*(\d+)", head.stdout)
        if " 200" not in head.stdout or not lengths:
            return "a file the server did not offer to a plain fetch", True
        name = Path(path).name
        said = _files(folder / "data" / "files", [(name, int(lengths[-1]), "", address)], budget)
        return f"the file itself: {said}", not said.startswith("fetched")
    for needle, why in (
        ("dryad", "Dryad hands files out to a browser only"),
        ("10.17632", "Mendeley Data hands files out to a browser only"),
        ("mendeley", "Mendeley Data hands files out to a browser only"),
        ("dandiarchive", "a DANDI set, usually large: to be chosen from by hand"),
        ("g-node", "a G-Node repository: to be fetched by hand"),
        ("crcns", "CRCNS needs an account"),
    ):
        if needle in lower:
            return f"not fetched: {why}", True
    return "", False


def arxiv_source(number: str, paper: Path) -> list[str]:
    """Fetch the authors' LaTeX of an arXiv article, unpack it and transcribe it. The lines
    for the note; none if arXiv has no LaTeX for it. Nothing of the source is run."""
    source = paper / "source"
    eprint = source / f"{number}.eprint"
    unpacked = source / "unpacked"
    out = paper / f"{number}.source.md"
    if not eprint.is_file():
        curl(f"https://arxiv.org/e-print/{number}", eprint, limit=1024**3, seconds=1800)
    if not eprint.is_file():
        return []
    if not unpacked.is_dir():
        try:
            with tarfile.open(eprint) as archive:
                members = archive.getmembers()
                if sum(m.size for m in members) > 4 * GB or any(
                    not (m.isfile() or m.isdir()) for m in members
                ):
                    return [f"    - `source/{eprint.name}`: not unpacked (links, or too large)."]
                archive.extractall(unpacked, filter="data")
        except tarfile.ReadError:
            # Not an archive: one LaTeX file, compressed, or a PDF where there is no LaTeX.
            try:
                single = gzip.decompress(eprint.read_bytes())
            except (OSError, EOFError):
                single = b""
            if b"\\documentclass" not in single:
                return [f"    - `source/{eprint.name}`: what arXiv serves as the source; no LaTeX."]
            unpacked.mkdir(parents=True)
            (unpacked / "main.tex").write_bytes(single)
    mains = [
        f
        for f in unpacked.rglob("*.tex")
        if "\\documentclass" in (text := f.read_text(errors="replace"))
        and "\\begin{document}" in text
    ]
    files = sum(1 for f in unpacked.rglob("*") if f.is_file())
    lines = [
        (
            f"    - `source/{eprint.name}`: **the authors' TeX source**, from "
            f"https://arxiv.org/e-print/{number}, unpacked in `source/unpacked/` ({files} files). "
            "Nothing in it was run."
        )
    ]
    if not mains:
        return [*lines, "    - No LaTeX file with a document in it was found there."]
    main = max(mains, key=lambda f: (f.name in {"main.tex", "ms.tex"}, f.stat().st_size))
    report = paper / f"{number}.source.report.txt"
    if not out.is_file():
        options = [part for b in sorted(unpacked.rglob("*.bbl")) for part in ("--bbl", str(b))]
        done = subprocess.run(
            [sys.executable, "-m", "drosophila_review", "tex", str(main), *options,
             "--out", str(out)],
            capture_output=True, text=True, check=False, timeout=1800,
        )  # fmt: skip
        report.write_text(done.stdout if out.is_file() else done.stderr[-1500:])
    said = report.read_text() if report.is_file() else ""
    if not out.is_file():
        return [*lines, f"    - The transcription from LaTeX failed: {said[-300:].strip()}"]
    where = main.relative_to(unpacked).as_posix()
    return [
        *lines,
        (
            f"    - `{out.name}`: **the transcription to read for maths and tables**, made from the "
            f"authors' LaTeX (`{where}`) with `uv run transcribe tex`. Its maths and tables are the "
            "authors' own text, not read from the page. What the tool reported:"
        ),
        *[f"        - {line}" for line in said.split("\n")[1:10] if line.strip()],
    ]


def read_pdf(target: Path, result: Result) -> list[str] | None:
    """Transcribe a PDF of the article, unless that was done, and say so in the note. The
    addresses its availability statement names; None if the text is too short to be the article."""
    markdown = target.with_suffix(".md")
    if not markdown.is_file():
        done = subprocess.run(
            [sys.executable, "-m", "drosophila_review", "pdf", str(target)],
            capture_output=True, text=True, check=False, timeout=5400,
        )  # fmt: skip
        target.with_suffix(".report.txt").write_text(done.stdout[-4000:])
    if not markdown.is_file():
        result.paper.append(f"    - The transcription of `{target.name}` failed.")
        return None
    text = markdown.read_text()
    if len(text) < THIN_TEXT:
        result.has_figures = False
        result.paper.append(
            f"    - `{markdown.name}`: a transcription of that PDF, {len(text):,} characters long. "
            "**Too short to be the article** (a scan with no text in it, or a single page): the "
            "article is still wanted."
        )
        return None
    result.has_text = True
    settled = target.with_suffix(".settled.txt")
    result.paper.append(
        f"    - `{markdown.name}`: the transcription, made from the PDF with `uv run transcribe "
        "pdf`. "
        + (
            f"**What was compared with the pages** (`{settled.name}`): "
            f"{settled.read_text().strip()}"
            if settled.is_file()
            else "**Not compared with the pages**: a PDF's text can give signs, tables and "
            "formulas wrongly."
        )
    )
    result.statement, found = markdown_links(text)
    return found


def take(entry: Entry, root: Path, budget: Budget) -> Result:
    """Fetch one source into its folder."""
    result = Result(entry)
    folder = root / entry.folder
    paper = folder / "paper"
    links = list(entry.extra)
    pubmed = re.search(r"pubmed\.ncbi\.nlm\.nih\.gov/(\d+)", entry.link)
    on_arxiv = "arxiv.org/abs/" in entry.link or urlparse(entry.link).path.lower().endswith(".pdf")
    central_only = "ncbi.nlm.nih.gov/pmc/" in entry.link and bool(entry.pmcid)
    is_article = entry.kind in {"article", "preprint", "review"} and (
        bool(entry.doi) or on_arxiv or central_only or pubmed is not None
    )
    home = f"https://doi.org/{entry.doi}" if entry.doi else entry.link
    xml_names: list[str] = []
    if is_article:
        query = quote(f'DOI:"{entry.doi}"')
        if not entry.doi:
            query = quote(
                f"PMCID:{entry.pmcid}"
                if central_only
                else f"EXT_ID:{pubmed.group(1)} AND SRC:MED"
                if pubmed
                else ""
            )
        # An article known only by its arXiv number is not looked for: a search for no
        # identifier answers with some unrelated record.
        found = api(f"{EPMC}/search?query={query}&format=json&resultType=core") if query else {}
        hits = cast(list[Json], cast(Json, found.get("resultList") or {}).get("result") or [])
        hit = hits[0] if hits else {}
        result.article.append(f"- Link: {home}")
        reviewed = re.match(r"10\.7554/eLife\.(\d+)", entry.doi, re.IGNORECASE)
        if not hit and reviewed:
            # eLife's reviewed preprints are not in Europe PMC under eLife's DOI. eLife's own
            # interface names the preprint that was reviewed, and Europe PMC may hold that.
            first = str(
                api(f"https://api.elifesciences.org/reviewed-preprints/{reviewed.group(1)}").get(
                    "doi"
                )
                or ""
            )
            if first:
                query = quote(f'DOI:"{first}"')
                found = api(f"{EPMC}/search?query={query}&format=json&resultType=core")
                hits = cast(
                    list[Json], cast(Json, found.get("resultList") or {}).get("result") or []
                )
                hit = hits[0] if hits else {}
                result.article.append(
                    f"- An eLife reviewed preprint. What follows is the preprint eLife reviewed "
                    f"(https://doi.org/{first}), which may differ from the version eLife shows."
                )
        journal = cast(Json, cast(Json, hit.get("journalInfo") or {}).get("journal") or {})
        if hit:
            said = f"{hit.get('title')} *{journal.get('title', '')}*, {hit.get('pubYear', '')}."
            result.article.append(
                f"- By Europe PMC's record: {said} "
                f"Open access: {'yes' if hit.get('isOpenAccess') == 'Y' else 'no'}"
                f"{', licence ' + str(hit['license']) if hit.get('license') else ''}."
            )
        ids = cast(Json, hit.get("fullTextIdList") or {}).get("fullTextId") or []
        candidates = list(
            dict.fromkeys([str(hit.get("pmcid") or entry.pmcid), *cast(list[str], ids)])
        )
        pmcid = ""
        xml = b""
        for candidate in [c for c in candidates if c and c != "None"]:
            target = paper / f"{candidate}.xml"
            if not target.is_file():
                status, body = curl(f"{EPMC}/{candidate}/fullTextXML", seconds=300)
                if status == 200 and b"<article" in body[:4000]:
                    paper.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(body)
            if target.is_file():
                pmcid, xml = candidate, target.read_bytes()
                break
        # A file fetched on an earlier run says where it is from by how it begins, or in a
        # file beside it.
        beside = paper / f"{pmcid}.origin.txt"
        origin = "from Europe PMC"
        if xml.startswith(JATS_HEAD):
            origin = "from PubMed Central by NCBI's E-utilities"
        elif beside.is_file():
            origin = beside.read_text().strip()
        central = str(hit.get("pmcid") or entry.pmcid)
        if not pmcid and central.startswith("PMC"):
            # In PubMed Central and outside Europe PMC's open set: NCBI's own service gives the
            # text unless the publisher has asked it not to, and then it says so.
            target = paper / f"{central}.xml"
            if not target.is_file():
                status, body = curl(
                    f"https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pmc&id={central[3:]}",
                    seconds=300,
                )
                article = re.search(rb"<article[\s>].*</article>", body, re.DOTALL)
                if status == 200 and article and b"<body" in body and b"does not allow" not in body:
                    paper.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(JATS_HEAD + article.group(0))
            if target.is_file():
                pmcid, xml = central, target.read_bytes()
                origin = "from PubMed Central by NCBI's E-utilities"
        held = central_files(central) if central.startswith("PMC") else {}
        if not pmcid and held:
            # NCBI's public data set has the text of some articles its E-utilities refuse.
            target = paper / f"{central}.xml"
            key = next((k for k in held if re.fullmatch(rf"{central}\.\d+\.xml", Path(k).name)), "")
            if key and not target.is_file():
                curl(f"{BUCKET}/{key}", target, limit=200 * 1024**2, seconds=600)
            if target.is_file():
                pmcid, xml = central, target.read_bytes()
                origin = "from PubMed Central's public data set (the pmc-oa-opendata bucket)"
                (paper / f"{central}.origin.txt").write_text(origin + "\n")
        if pmcid:
            markdown = paper / f"{pmcid}.md"
            report = ""
            if not markdown.is_file():
                done = subprocess.run(
                    [sys.executable, "-m", "drosophila_review", "jats", str(paper / f"{pmcid}.xml")],
                    capture_output=True, text=True, check=False, timeout=3600,
                )  # fmt: skip
                report = done.stdout.strip() if done.returncode == 0 else done.stderr.strip()[-600:]
                (paper / f"{pmcid}.report.txt").write_text(report)
            elif (paper / f"{pmcid}.report.txt").is_file():
                report = (paper / f"{pmcid}.report.txt").read_text()
            result.paper.append(f"    - `{pmcid}.xml`: the full text as JATS XML, {origin}.")
            if markdown.is_file():
                result.has_text = True
                result.paper.append(
                    f"    - `{pmcid}.md`: **the transcription to read**, made from that XML with "
                    "`uv run transcribe jats`. What the tool reported:"
                )
                result.paper += [
                    f"        - {line}" for line in report.split("\n")[1:16] if line.strip()
                ]
            else:
                result.paper.append(f"    - The transcription failed: {report[:300]}")
            result.statement, found_links, xml_names = statement_and_links(xml)
            links += found_links
            archive = folder / "data" / "supplementary.zip"
            into = folder / "data" / "supplementary"
            if not into.is_dir():
                status, _ = curl(
                    f"{EPMC}/{pmcid}/supplementaryFiles", archive, limit=4 * GB, seconds=3600
                )
                if status == 200 and archive.is_file() and zipfile.is_zipfile(archive):
                    try:
                        safe_unzip(archive, into, 8 * GB)
                    except (ValueError, zipfile.BadZipFile, OSError) as error:
                        result.supplementary.append(
                            f"- Europe PMC's archive was not unpacked: {error}."
                        )
                archive.unlink(missing_ok=True)
            # What PubMed Central's public data set has and Europe PMC's archive has not.
            have = {f.name for f in into.rglob("*")} if into.is_dir() else set[str]()
            more = {
                key: size
                for key, size in held.items()
                if not Path(key).name.startswith(f"{central}.") and Path(key).name not in have
            }
            extra = folder / "data" / "pmc"
            if more and sum(more.values()) <= 4 * GB:
                for key, size in more.items():
                    target = extra / Path(key).name
                    if not target.is_file():
                        curl(f"{BUCKET}/{key}", target, limit=size + 1024, seconds=3600)
            if extra.is_dir():
                got = sorted(f for f in extra.iterdir() if f.is_file() and not by_product(f))
                have |= {f.name for f in got}
                result.has_figures = result.has_figures or any(
                    f.suffix.lower() in FIGURE for f in got
                )
                size = sum(f.stat().st_size for f in got) / 1024**2
                result.supplementary.append(
                    f"- Directory: data/pmc/, from PubMed Central's public data set (the "
                    f"pmc-oa-opendata bucket): {len(got)} files, {size:,.1f} MB: "
                    f"{', '.join(f'`{f.name}`' for f in got[:40])}"
                    f"{f', and {len(got) - 40} more' if len(got) > 40 else ''}."
                )
            key = next((k for k in held if re.fullmatch(rf"{central}\.\d+\.pdf", Path(k).name)), "")
            if key:
                target = paper / f"{central}.pdf"
                if not target.is_file():
                    curl(f"{BUCKET}/{key}", target, limit=400 * 1024**2, seconds=1800)
                if target.is_file():
                    result.has_figures = True
                    result.paper.append(
                        f"    - `{central}.pdf`: PubMed Central's PDF of the article, from its "
                        "public data set."
                    )
            if into.is_dir():
                had = [
                    (str(f.relative_to(into)), f.stat().st_size)
                    for f in sorted(into.rglob("*"))
                    if f.is_file() and not by_product(f)
                ]
                figures = [name for name, _ in had if Path(name).suffix.lower() in FIGURE]
                others = [name for name, _ in had if Path(name).suffix.lower() not in FIGURE]
                result.has_figures = result.has_figures or bool(figures)
                size = sum(size for _, size in had) / 1024**2
                result.supplementary.append(
                    f"- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: "
                    f"{len(had)} files, {size:,.1f} MB. {len(figures)} are images (the article's "
                    f"figures among them)."
                )
                if others:
                    rest = f", and {len(others) - 40} more" if len(others) > 40 else ""
                    result.supplementary.append(
                        f"- The other files: {', '.join(f'`{o}`' for o in others[:40])}{rest}."
                    )
            missing = [name for name in xml_names if name not in have]
            if missing and (into.is_dir() or extra.is_dir()):
                result.wanted.append(
                    f"supplementary files the article lists that are in neither Europe PMC's "
                    f"archive nor PubMed Central's data set: {', '.join(missing[:12])}"
                )
            elif missing:
                result.wanted.append(
                    f"the supplementary files ({len(xml_names)} listed in the article's XML)"
                )
        listed = cast(
            list[Json], cast(Json, hit.get("fullTextUrlList") or {}).get("fullTextUrl") or []
        )
        # Copies the record lists as free: a repository's, or Europe PMC's own of a preprint.
        # A publisher's address among them answers a plain fetch or it does not.
        free = [
            str(u.get("url"))
            for u in listed
            if u.get("documentStyle") == "pdf"
            and u.get("availability") in {"Free", "Open access"}
            and "pdf=render" not in str(u.get("url"))
        ]
        own = pdf_addresses(entry.doi, entry.link)
        for address in list(dict.fromkeys([*own, *free])):
            name = (
                re.sub(r"[^\w.-]", "-", address.split("/")[-1].split("?")[0] or "article")
                or "article"
            )
            name = name if name.endswith(".pdf") else f"{name}.pdf"
            if name == "pdf.pdf" or name.startswith("file"):
                name = re.sub(r"[^\w.-]", "-", entry.doi.split("/")[-1]) + ".pdf"
            if address not in own and (len(name) > 80 or "%" in address or "?" in address):
                name = re.sub(r"[^\w.-]", "-", entry.doi.split("/")[-1]) + ".copy.pdf"
            target = paper / name
            if not target.is_file():
                curl(address, target, limit=400 * 1024**2, seconds=1800)
                if target.is_file() and target.read_bytes()[:4] != b"%PDF":
                    target.unlink()
            if target.is_file():
                # A copy that is not the publisher's may be a page or two (an abstract, a
                # cover sheet): it is taken for the article only if it has the size of one.
                whole = address in own or target.stat().st_size >= THIN_PDF
                result.has_figures = result.has_figures or whole
                if address in own:
                    whose = "arXiv's" if "arxiv.org/" in address else "the journal's"
                    result.paper.append(f"    - `{name}`: {whose} PDF, from {address}")
                else:
                    result.paper.append(
                        f"    - `{name}`: a PDF from {address}, a copy Europe PMC's record lists "
                        "as free. It may be the accepted manuscript or a preprint and not the "
                        "journal's pages."
                    )
                if not result.has_text:
                    found_links = read_pdf(target, result)
                    if found_links is None:
                        continue
                    links += found_links
                on = re.search(r"arxiv\.org/pdf/([\w.]+?)(?:v\d+)?(?:\.pdf)?$", address)
                if on and whole:
                    result.paper += arxiv_source(on.group(1), paper)
                if whole:
                    break
        # What a person has put in the folder: a PDF of the article in `paper/`, the
        # supplementary files in `data/`.
        named = {line.split("`")[1] for line in result.paper if line.count("`") >= 2}
        for target in sorted(paper.glob("*.pdf")) if paper.is_dir() else []:
            if target.name in named:
                continue
            result.has_figures = True
            result.paper.append(f"    - `{target.name}`: a PDF a person put there.")
            if not result.has_text:
                links += read_pdf(target, result) or []
        data = folder / "data"
        placed = (
            sorted(f.name for f in data.iterdir() if f.is_file() and not by_product(f))
            if data.is_dir()
            else []
        )
        if placed:
            result.supplementary.append(
                f"- In data/, put there by a person: {', '.join(f'`{name}`' for name in placed[:40])}."
            )
            if len(placed) >= len(xml_names):
                result.wanted = [w for w in result.wanted if "supplementary files" not in w]
        if not result.has_text:
            result.wanted.append(
                f"the article itself ({home}): it is not in Europe PMC's open "
                "set and its publisher does not serve a plain fetch"
            )
        elif not result.has_figures:
            result.wanted.append(f"the article's PDF, for its figures ({home}): the text is in")
    elif entry.link:
        links.insert(0, entry.link)
    handled = 0
    seen: set[str] = set()

    def bare(link: str) -> str:
        return re.sub(r"^https?://(?:www\.|dx\.)?(?:doi\.org/)?", "", link.lower()).rstrip("/")

    every = {bare(link) for link in links}
    for link in list(dict.fromkeys(links)):
        key = bare(link)
        if key in seen or (is_article and key == entry.doi.lower()):
            continue
        seen.add(key)
        said, person = fetch_link(link, folder, budget)
        if "did not answer" in said and any(
            other != key and key.startswith(other) and len(key) - len(other) <= 2 for other in every
        ):
            continue  # the same address with a footnote's number run into it
        if said:
            handled += 1
            result.links.append(f"- {link}: {said}")
            if person:
                result.wanted.append(f"{link}: {said}")
        elif link in entry.extra or (not is_article and link == entry.link):
            result.links.append(f"- {link}: not a kind of address the program fetches.")
            result.wanted.append(f"{link}: to be looked at by hand")
        elif urlparse(link).netloc and not re.search(r"doi\.org/10\.\d{4}/(?!m9|zenodo)", link):
            result.links.append(f"- {link}: named in the statement; not fetched.")
    if not is_article and not handled and not result.wanted:
        result.wanted.append(f"{entry.link or entry.name}: to be fetched by hand")
    return result


def note(result: Result, today: str) -> str:
    """The source's note, as the program writes it."""
    entry = result.entry
    lines = [
        "## Sources",
        "",
        (
            f"Fetched: {today}, by `uv run intake`, unattended. **Nothing here was looked at by a "
            "reader.** This is what the program fetched and what its checks reported."
        ),
        "",
    ]
    if result.article or result.paper:
        lines += ["### Paper", "", *result.article]
        if result.paper:
            lines += ["- Directory: paper/", *result.paper]
        lines.append("")
    if result.supplementary:
        lines += ["### Figures and supplementary files", "", *result.supplementary, ""]
    if result.statement or result.links:
        lines += ["### Data and code", ""]
        if result.statement:
            lines.append(
                f'- The article\'s own statement, as the file has it: "{result.statement}"'
            )
        elif entry.kind in {"article", "preprint", "review"}:
            lines.append("- No statement on data or code was found in the text.")
        lines += [*result.links, ""]
    if result.wanted:
        lines += ["### Still wanted", "", *[f"- {wanted}" for wanted in result.wanted], ""]
    return "\n".join(lines)


def written(existing: str, report: str) -> str:
    """The text of a source's note after a fetch. A note the program wrote is written again;
    a note a reader wrote is kept, with the program's report as its last section."""
    if (
        not existing.strip()
        or existing.startswith("## Sources\n\nFetched: ")
        and ("by `uv run intake`, unattended" in existing[:200])
    ):
        return report
    kept = existing.split("\n## Unattended fetch\n", maxsplit=1)[0].rstrip("\n")
    body = report.removeprefix("## Sources\n\n")
    return f"{kept}\n\n## Unattended fetch\n\n{body}"


def update_index(index: str, entry: Entry, wanted: list[str], today: str) -> str:
    """The index with this source's box ticked, or with what is still wanted under it."""
    lines = index.split("\n")
    start = next(
        (
            i
            for i, line in enumerate(lines)
            if re.fullmatch(rf"#### \[.\] {re.escape(entry.name)}", line)
        ),
        None,
    )
    if start is None:
        return index
    end = next((i for i in range(start + 1, len(lines)) if lines[i].startswith("#")), len(lines))
    block = [line for line in lines[start:end] if not line.startswith("- **Still wanted")]
    block[0] = f"#### [{' ' if wanted else 'x'}] {entry.name}"
    if wanted:
        at = next((i for i, line in enumerate(block) if line.startswith("- **Link:**")), 1)
        said = "; ".join(w.rstrip(".") for w in wanted)
        block.insert(at + 1, f"- **Still wanted ({today}, after an unattended fetch):** {said}.")
    return "\n".join([*lines[:start], *block, *lines[end:]])


DOCUMENT = {".pdf", ".docx", ".doc"}
TRANSCRIBED = "## Supplementary documents transcribed"


def documents(folder: Path) -> list[Path]:
    """The supplementary documents of a source: the PDF and Word files of its `data/`, of
    Europe PMC's archive and of PubMed Central's files. Not those of a deposit."""
    data = folder / "data"
    found: list[Path] = []
    for place in (data, data / "supplementary", data / "pmc"):
        if place.is_dir():
            found += [f for f in place.rglob("*") if place != data or f.parent == data]
    return sorted(
        f
        for f in found
        if f.is_file() and f.suffix.lower() in DOCUMENT and "_artifacts" not in f.parts
    )


def transcribe_document(document: Path) -> str:
    """Transcribe one supplementary document beside itself. What happened, in a word."""
    what = "pdf" if document.suffix.lower() == ".pdf" else "doc"
    try:
        done = subprocess.run(
            [sys.executable, "-m", "drosophila_review", what, str(document)],
            capture_output=True, text=True, check=False, timeout=3600,
        )  # fmt: skip
    except subprocess.TimeoutExpired:
        document.with_suffix(".report.txt").write_text("the transcription ran over an hour\n")
        return "ran over an hour"
    made = document.with_suffix(".md").is_file()
    said = done.stdout if made else f"the transcription failed\n{done.stderr[-1500:]}"
    document.with_suffix(".report.txt").write_text(said[:20000])
    return "done" if made else "failed"


def transcribed_section(folder: Path) -> str:
    """What a source's note says of the supplementary documents that have a transcription."""
    lines: list[str] = []
    for document in documents(folder):
        markdown = document.with_suffix(".md")
        report = document.with_suffix(".report.txt")
        said = report.read_text() if report.is_file() else ""
        where = document.relative_to(folder).as_posix()
        if not markdown.is_file():
            if said:
                lines.append(f"- `{where}`: not transcribed ({said.splitlines()[0][:80]}).")
            continue
        size = len(markdown.read_text(errors="replace"))
        pages = re.search(r"pages: (\d+); characters of text: (\d+)", said)
        settle = re.search(r"places to settle against the page: (\d+)", said)
        blank = re.search(r"pages with almost no text[^:]*: (.*)", said)
        about = f"{size:,} characters"
        if pages:
            about += f" from {pages.group(1)} pages"
        if blank:
            about += f"; pages with almost no text: {blank.group(1)[:60]}"
        if settle and settle.group(1) != "0":
            about += f"; {settle.group(1)} places to settle against the page"
        settled = document.with_suffix(".settled.txt")
        if settled.is_file():
            about += f". Compared with the pages: {settled.read_text().strip().rstrip('.')}"
        lines.append(f"- `{where}` → `{markdown.name}` beside it: {about}.")
    if not lines:
        return ""
    head = (
        "By `uv run intake --supplementary`. **Not compared with the pages** unless its line "
        "says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a "
        "picture has no text. Each has its report beside it (`.report.txt`)."
    )
    return "\n".join([TRANSCRIBED, "", head, "", *lines, ""])


def with_transcribed(note_text: str, section: str) -> str:
    """A note with its section on transcribed supplementary documents written again."""
    kept = re.split(rf"\n{re.escape(TRANSCRIBED)}\n", note_text, maxsplit=1)[0].rstrip("\n")
    return f"{kept}\n\n{section}" if section else f"{kept}\n"


def _given_up(report: Path) -> bool:
    """Whether a document was tried and is not to be tried again: one that ran over the time.
    One whose conversion failed is tried again, since the converter may have learnt its kind."""
    return report.is_file() and "the transcription failed" not in report.read_text()


def supplementary(root: Path, workers: int, only: list[str]) -> None:
    """Transcribe every supplementary document that has no transcription, and say so in its
    source's note."""
    folders = sorted(d for d in root.iterdir() if d.is_dir() and (not only or d.name in only))
    todo = [
        f
        for folder in folders
        for f in documents(folder)
        if not f.with_suffix(".md").is_file() and not _given_up(f.with_suffix(".report.txt"))
    ]
    print(f"{len(todo)} documents to transcribe", flush=True)

    def one(document: Path) -> None:
        said = transcribe_document(document)
        print(f"{document.relative_to(root).as_posix()}\t{said}", flush=True)

    with ThreadPoolExecutor(max_workers=workers) as pool:
        list(pool.map(one, todo))
    for folder in folders:
        notes = sorted(folder.glob("*.md"))
        section = transcribed_section(folder)
        if len(notes) == 1 and (section or TRANSCRIBED in notes[0].read_text(encoding="utf-8")):
            text = notes[0].read_text(encoding="utf-8")
            notes[0].write_text(with_transcribed(text, section), encoding="utf-8")


def wanted_list(index: str) -> str:
    """What is still wanted of the unticked sources, as the index has it: the articles by the
    site that has them, and then the rest. The A's first in each."""
    sites: dict[str, list[str]] = {}
    rest: list[str] = []
    grades = {entry.name: entry for entry in entries(index)}
    for block in re.split(r"\n(?=#### \[.\] )", index)[1:]:
        head = re.match(r"#### \[ \] (.+)", block)
        still = re.search(r"^- \*\*Still wanted[^*]*\*\* (.*)$", block, re.MULTILINE)
        if head is None or still is None or head.group(1).strip() not in grades:
            continue
        entry = grades[head.group(1).strip()]
        line = f"- {entry.grade} · {entry.name} · `{entry.folder}`"
        for want in still.group(1).rstrip(".").split("; "):
            article = re.match(r"the article(?: itself|'s PDF, for its figures) \((\S+?)\)", want)
            if article:
                whole = "the article" if "itself" in want else "the PDF only (the text is in)"
                site = DOI_SITES.get(entry.doi.split("/")[0], urlparse(article.group(1)).netloc)
                sites.setdefault(site, []).append(f"{line} · {whole} · {article.group(1)}")
            else:
                rest.append(f"{line} · {want}")
    out: list[str] = []
    for site, lines in sorted(sites.items(), key=lambda item: -len(item[1])):
        out += [f"## {site} ({len(lines)})", "", *sorted(lines), ""]
    out += [f"## Supplementary files, data and code ({len(rest)})", "", *sorted(rest), ""]
    return "\n".join(out)


def with_notes(index: str, root: Path) -> str:
    """The index with each source's note linked beside its folder, where the folder has one."""

    def linked(match: re.Match[str]) -> str:
        notes = sorted((root / match.group(1).strip("/")).glob("*.md"))
        if len(notes) != 1:
            return match.group(0)
        return f"- **Folder:** `{match.group(1)}` · [[{notes[0].stem}]]"

    return re.sub(
        r"^- \*\*Folder:\*\* `([^`]+)`(?: · \[\[[^\]]*\]\])?$", linked, index, flags=re.MULTILINE
    )


def main() -> None:
    parser = argparse.ArgumentParser(prog="intake", description=(__doc__ or "").split("\n\n")[0])
    parser.add_argument("--index", type=Path, default=Path("vault/source/index.md"))
    parser.add_argument("--grade", default="ABC", help="the grades to fetch, as in AB")
    parser.add_argument("--only", nargs="*", default=[], help="folders to fetch, and no others")
    parser.add_argument("--limit", type=int, default=0, help="stop after this many sources")
    parser.add_argument("--workers", type=int, default=4)
    parser.add_argument(
        "--list", action="store_true", help="fetch nothing: print what is still wanted, by site"
    )
    parser.add_argument(
        "--again", action="store_true", help="with --only: take those sources even if ticked"
    )
    parser.add_argument(
        "--supplementary",
        action="store_true",
        help="fetch nothing: transcribe the supplementary documents that have no transcription",
    )
    parser.add_argument("--each-gb", type=int, default=10, help="the most one deposit may be")
    parser.add_argument("--total-gb", type=int, default=200, help="the most data in one run")
    args = parser.parse_args()

    root = args.index.parent
    if args.list:
        print(wanted_list(args.index.read_text(encoding="utf-8")))
        return
    if args.supplementary:
        supplementary(root, args.workers, args.only)
        return
    today = datetime.date.today().isoformat()
    budget = Budget(args.total_gb * GB, args.each_gb * GB)
    lock = threading.Lock()
    todo = [
        entry
        for entry in entries(args.index.read_text(encoding="utf-8"))
        if (entry.mark == " " or (args.again and entry.folder in args.only))
        and entry.grade in args.grade
        and (not args.only or entry.folder in args.only)
    ]
    todo.sort(key=lambda entry: entry.grade)  # the A's first, each grade in the index's order
    if args.limit:
        todo = todo[: args.limit]
    print(f"{len(todo)} sources to fetch", flush=True)

    def one(entry: Entry) -> None:
        try:
            result = take(entry, root, budget)
        except FAILURES as error:  # one source's failure must not stop the night's run
            result = Result(
                entry, wanted=[f"the fetch failed and is to be run again: {error!r}"[:300]]
            )
        folder = root / entry.folder
        folder.mkdir(parents=True, exist_ok=True)
        path = folder / f"{note_name(entry.name)}.md"
        existing = path.read_text(encoding="utf-8") if path.is_file() else ""
        text = written(with_transcribed(existing, ""), note(result, today))
        path.write_text(with_transcribed(text, transcribed_section(folder)), encoding="utf-8")
        with lock:
            text = args.index.read_text(encoding="utf-8")
            args.index.write_text(update_index(text, entry, result.wanted, today), encoding="utf-8")
            state = "done" if not result.wanted else f"wanted: {len(result.wanted)}"
            print(f"{entry.folder}\t{state}\t{'; '.join(result.wanted)[:200]}", flush=True)

    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        list(pool.map(one, todo))
    index = args.index.read_text(encoding="utf-8")
    args.index.write_text(with_notes(index, root), encoding="utf-8")
    print(f"left of the limit: {budget.left / GB:.1f} GB", flush=True)


if __name__ == "__main__":
    main()
