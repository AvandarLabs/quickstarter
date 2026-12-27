"""Download exact free asset variants from approved publishers."""

import argparse
import hashlib
import json
import os
import re
import sys
import tempfile
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Optional
from urllib.error import URLError
from urllib.parse import urlencode, urlsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener


USER_AGENT = "Quickstarter-MakeGameV0-AssetDownloader/1.0"
QUIXEL_SELLER = "o-cbf5bbfdb340d6a839b5520cb31328"
FAB_EULA = "https://www.fab.com/eula"
FAB_FORMATS = {"texture-set", "gltf", "fbx", "obj"}
FILE_SUFFIXES = {".jpg", ".jpeg", ".png", ".exr", ".hdr", ".tif", ".tiff", ".zip", ".glb", ".fbx", ".obj"}
SAFE_VALUE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*")


class AssetError(ValueError):
    """An invalid request, an upstream change, or an integrity failure."""


@dataclass(frozen=True)
class Source:
    api_host: str
    file_hosts: frozenset
    license_url: str


SOURCES = {
    "polyhaven": Source(
        "api.polyhaven.com", frozenset({"dl.polyhaven.org"}), "https://polyhaven.com/license"
    ),
    "ambientcg": Source(
        "ambientcg.com",
        frozenset({"ambientcg.com", "acg-download.struffelproductions.com"}),
        "https://docs.ambientcg.com/license/",
    ),
    "fab-quixel": Source(
        "www.fab.com",
        frozenset({"emp-fastly-stitched.epicgamescdn.com", "content-download-emp.distro.on.epicgames.com"}),
        FAB_EULA,
    ),
}


@dataclass(frozen=True, order=True)
class Asset:
    source: str
    id: str
    variant: str
    sha256: Optional[str] = None


@dataclass(frozen=True)
class Download:
    name: str
    url: str
    size: int
    license: str
    md5: Optional[str] = None


def validate_filename(name: str) -> None:
    if not SAFE_VALUE.fullmatch(name) or Path(name).suffix.lower() not in FILE_SUFFIXES:
        raise AssetError("Unsupported or unsafe asset filename")


def validate_asset(asset: Asset) -> None:
    if asset.source not in SOURCES:
        raise AssetError(f"Source is outside the allowlist: {asset.source}")
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]{0,127}", asset.id):
        raise AssetError("Supply a vendor asset ID")
    parts = asset.variant.split("/")
    if not all(SAFE_VALUE.fullmatch(part) for part in parts):
        raise AssetError("Invalid variant selector")
    if asset.sha256 is not None and not re.fullmatch(r"[0-9a-f]{64}", asset.sha256):
        raise AssetError("Invalid pinned SHA-256")
    if asset.source == "fab-quixel":
        if not re.fullmatch(r"[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}", asset.id):
            raise AssetError("Fab requires a listing UUID")
        if len(parts) != 2 or parts[0] not in FAB_FORMATS:
            raise AssetError("Fab requires a portable format and exact artifact filename")
        validate_filename(parts[1])
    elif asset.source == "ambientcg":
        if len(parts) != 1:
            raise AssetError("ambientCG requires a single variant filename")
        validate_filename(asset.variant)
    elif len(parts) != 3:
        raise AssetError("Poly Haven requires map/resolution/format")


def parse_manifest(manifest: list) -> list:
    if not isinstance(manifest, list) or not manifest:
        raise AssetError("The manifest must be a nonempty array")
    assets = []
    seen = set()
    for entry in manifest:
        if not isinstance(entry, dict) or not all(isinstance(value, str) for value in entry.values()):
            raise AssetError("Manifest entries must be objects with string values")
        asset = Asset(**entry)
        validate_asset(asset)
        key = (asset.source, asset.id, asset.variant)
        if key in seen:
            raise AssetError("Duplicate asset variant")
        seen.add(key)
        assets.append(asset)
    return sorted(assets)


def validate_url(url: str, hosts: frozenset) -> None:
    parts = urlsplit(url)
    if parts.scheme != "https" or parts.netloc not in hosts:
        raise AssetError("Request blocked: HTTPS download host is outside the source allowlist")


class AllowlistedRedirects(HTTPRedirectHandler):
    """Apply the same host rule before opening each redirect."""

    def __init__(self, hosts: frozenset):
        self.hosts = hosts

    def redirect_request(self, request, response, code, message, headers, new_url):
        validate_url(new_url, self.hosts)
        return super().redirect_request(request, response, code, message, headers, new_url)


def open_https(url: str, hosts: frozenset, accept: str):
    validate_url(url, hosts)
    opener = build_opener(AllowlistedRedirects(hosts))
    request = Request(url, headers={"User-Agent": USER_AGENT, "Accept": accept})
    return opener.open(request, timeout=60)


def read_json(asset: Asset, path: str) -> dict:
    source = SOURCES[asset.source]
    with open_https(f"https://{source.api_host}{path}", frozenset({source.api_host}), "application/json") as response:
        return json.load(response)


def only_match(entries: list, key: str, value: str) -> dict:
    matches = [entry for entry in entries if entry.get(key) == value]
    if len(matches) != 1:
        raise AssetError(f"Expected one published match for {value}")
    return matches[0]


def resolve_polyhaven(asset: Asset) -> Download:
    channel, size, encoding = asset.variant.split("/")
    item = read_json(asset, f"/files/{asset.id}")[channel][size][encoding]
    name = Path(urlsplit(item["url"]).path).name
    return Download(name, item["url"], item["size"], "CC0-1.0", item["md5"])


def resolve_ambientcg(asset: Asset) -> Download:
    query = urlencode({"id": asset.id, "include": "downloads"})
    entry = only_match(read_json(asset, f"/api/v3/assets?{query}")["assets"], "id", asset.id)
    url_path = f"/get?{urlencode({'file': asset.variant})}"
    url = f"https://ambientcg.com{url_path}"
    item = only_match(entry["downloads"], "url", url)
    return Download(asset.variant, url, item["size"], "CC0-1.0")


def resolve_fab(asset: Asset, accepted_eula: bool) -> Download:
    if not accepted_eula:
        raise AssetError(f"Fab EULA acceptance is required before downloading: {FAB_EULA}")
    asset_format, filename = asset.variant.split("/")
    path = f"/p/agents/listings/{asset.id}"
    details = read_json(asset, path)
    if details["uid"] != asset.id or details["user"]["sellerId"] != QUIXEL_SELLER:
        raise AssetError("Only Quixel Megascans' verified Fab seller is allowed")
    if details.get("isMature") is not False or details.get("externalUrl") is not None:
        raise AssetError("Fab listing must be non-mature and hosted by Fab")
    tiers = {item["slug"] for item in details["licenses"]
             if item["group"] == "standard" and item["isFree"] is True}
    if details.get("isFree") is not True or not {"personal", "professional"} <= tiers:
        raise AssetError("Both Fab Standard tiers must be free")
    formats = [item["assetFormatType"] for item in details["assetFormats"]]
    only_match(formats, "code", asset_format)
    query = urlencode({"asset_format": asset_format, "user_accepted_eula": "true"})
    info = read_json(asset, f"{path}/download-info?{query}")
    item = only_match(info["downloadInfo"], "name", filename)
    return Download(filename, item["downloadUrl"], item["fileSize"], "Fab Standard")


def resolve(asset: Asset, accepted_eula: bool) -> Download:
    if asset.source == "polyhaven":
        download = resolve_polyhaven(asset)
    elif asset.source == "ambientcg":
        download = resolve_ambientcg(asset)
    else:
        download = resolve_fab(asset, accepted_eula)
    validate_url(download.url, SOURCES[asset.source].file_hosts)
    validate_filename(download.name)
    return download


def sha256_file(path: Path) -> str:
    with path.open("rb") as source:
        digest = hashlib.sha256()
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
        return digest.hexdigest()


def fetch(asset: Asset, item: Download, output: Path) -> str:
    validate_filename(item.name)
    if type(item.size) is not int or item.size <= 0:
        raise AssetError("Expected a positive file size from the vendor")
    target = output / asset.source / asset.id / item.name
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.is_file() and asset.sha256 and sha256_file(target) == asset.sha256:
        return asset.sha256

    with tempfile.TemporaryDirectory(dir=target.parent) as temporary:
        staged = Path(temporary) / item.name
        with open_https(item.url, SOURCES[asset.source].file_hosts, "application/octet-stream") as response:
            with staged.open("wb") as stream:
                remaining_bytes = item.size
                vendor_md5 = hashlib.md5(usedforsecurity=False)
                for block in iter(lambda: response.read(1024 * 1024), b""):
                    remaining_bytes -= len(block)
                    if remaining_bytes < 0:
                        raise AssetError(f"File exceeds the published size: {item.name}")
                    vendor_md5.update(block)
                    stream.write(block)
        if remaining_bytes or (item.md5 and vendor_md5.hexdigest() != item.md5):
            raise AssetError(f"File does not match the vendor's size or checksum: {item.name}")
        digest = sha256_file(staged)
        if asset.sha256 and asset.sha256 != digest:
            raise AssetError(f"File does not match the pinned SHA-256: {item.name}")
        try:
            os.link(staged, target)
        except FileExistsError:
            if digest != sha256_file(target):
                raise AssetError(f"Existing asset has different contents: {target}")
        return digest


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--fab-eula-accepted", action="store_true",
                        help="Use only after the downloading user accepts the Fab EULA for this project")
    arguments = parser.parse_args()
    try:
        assets = parse_manifest(json.loads(arguments.manifest.read_text()))
        downloads = [(asset, resolve(asset, arguments.fab_eula_accepted)) for asset in assets]
        receipts = []
        for asset, download in downloads:
            digest = fetch(asset, download, arguments.output)
            receipts.append({
                **asdict(asset), "sha256": digest, "file": download.name,
                "bytes": download.size, "license": download.license,
                "license_url": SOURCES[asset.source].license_url,
            })
            print(f"{asset.source}/{asset.id}: {download.name}")
        receipt = arguments.output / "receipts.json"
        with tempfile.NamedTemporaryFile(mode="w", dir=arguments.output, delete=False) as stream:
            temporary = Path(stream.name)
            json.dump(receipts, stream, indent=2, sort_keys=True)
            stream.write("\n")
        temporary.replace(receipt)
    except URLError as error:
        print(f"Download request failed: {error.reason}", file=sys.stderr)
        return 1
    except (AssetError, KeyError, OSError, TypeError, ValueError) as error:
        print(f"Asset download stopped: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
