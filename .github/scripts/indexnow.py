#!/usr/bin/env python3
"""Submits the URLs of a deployed site to IndexNow (https://www.indexnow.org/).

Run by vitrine.yml and site.yml after a deployment. It reads the live sitemaps (a sitemap
index is followed), keeps the URLs of the given host, checks that the key file is served at
https://<host>/<key>.txt with the key as its content, then posts the list to
api.indexnow.org, which shares it with every participating search engine (Bing, Yandex,
Seznam, Naver, Yep…).

The key is public by design: it only proves that whoever submits owns the site. It is not a
secret and lives in the workflows and in the key files of both sites.

Standard library only. Exit status 1 on any failure; the workflows run this step with
continue-on-error, so a refusal never fails a deployment.

    indexnow.py --host hirzla.fr --key KEY https://hirzla.fr/sitemap.xml
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import time
import urllib.error
import urllib.request
import xml.etree.ElementTree as ET
from urllib.parse import urlsplit

ENDPOINT = "https://api.indexnow.org/indexnow"
USER_AGENT = "hirzla-indexnow/1 (+https://github.com/Phdhebde/Hirzla)"
MAX_URLS = 10_000  # IndexNow limit per request
NS = "{http://www.sitemaps.org/schemas/sitemap/0.9}"


def fetch(url: str, attempts: int = 4) -> bytes:
    """GET with a few retries: a freshly deployed site can take a moment to serve."""
    last: Exception | None = None
    for i in range(attempts):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
            with urllib.request.urlopen(req, timeout=30) as resp:
                return resp.read()
        except (urllib.error.URLError, TimeoutError) as e:
            last = e
            time.sleep(5 * (i + 1))
    raise RuntimeError(f"cannot fetch {url}: {last}")


def sitemap_urls(url: str, host: str, seen: set[str]) -> list[str]:
    if url in seen:
        return []
    seen.add(url)
    root = ET.fromstring(fetch(url))
    locs = [(e.text or "").strip() for e in root.iter(f"{NS}loc")]
    if root.tag == f"{NS}sitemapindex":
        out: list[str] = []
        for loc in locs:
            if urlsplit(loc).hostname == host:
                out += sitemap_urls(loc, host, seen)
        return out
    if root.tag != f"{NS}urlset":
        raise RuntimeError(f"{url} is not a sitemap")
    return [loc for loc in locs if urlsplit(loc).scheme == "https" and urlsplit(loc).hostname == host]


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--host", required=True, help="site host, such as hirzla.fr")
    p.add_argument("--key", required=True, help="IndexNow key (8 to 128 characters: a-z A-Z 0-9 -)")
    p.add_argument("--dry-run", action="store_true", help="list the URLs, send nothing")
    p.add_argument("sitemaps", nargs="+", help="sitemap or sitemap index URLs")
    a = p.parse_args()

    if not re.fullmatch(r"[A-Za-z0-9-]{8,128}", a.key):
        print("::error::invalid IndexNow key", file=sys.stderr)
        return 1

    urls: list[str] = []
    seen: set[str] = set()
    for sm in a.sitemaps:
        urls += sitemap_urls(sm, a.host, seen)
    urls = list(dict.fromkeys(urls))
    if not urls:
        print(f"::error::no URL of {a.host} found in the sitemaps", file=sys.stderr)
        return 1
    if len(urls) > MAX_URLS:
        print(f"::warning::{len(urls)} URLs, only the first {MAX_URLS} are sent")
        urls = urls[:MAX_URLS]
    print(f"{len(urls)} URLs of {a.host}")

    key_location = f"https://{a.host}/{a.key}.txt"
    served = fetch(key_location).decode("utf-8", "replace").strip()
    if served != a.key:
        print(f"::error::{key_location} does not contain the key", file=sys.stderr)
        return 1

    if a.dry_run:
        print("\n".join(urls))
        return 0

    body = json.dumps({"host": a.host, "key": a.key, "keyLocation": key_location, "urlList": urls}).encode()
    req = urllib.request.Request(
        ENDPOINT,
        data=body,
        method="POST",
        headers={"Content-Type": "application/json; charset=utf-8", "User-Agent": USER_AGENT},
    )
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            print(f"IndexNow: HTTP {resp.status}, {len(urls)} URLs submitted")
            return 0
    except urllib.error.HTTPError as e:
        # 400 bad request, 403 key not valid, 422 URLs not of this host, 429 too many requests.
        print(f"::error::IndexNow refused the submission: HTTP {e.code} {e.reason}", file=sys.stderr)
        return 1
    except urllib.error.URLError as e:
        print(f"::error::IndexNow unreachable: {e.reason}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (RuntimeError, ET.ParseError) as e:
        print(f"::error::{e}", file=sys.stderr)
        sys.exit(1)
