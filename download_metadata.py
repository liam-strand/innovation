# /// script
# dependencies = ["beautifulsoup4"]
# ///

import asyncio
import json
import os
import re
import urllib.request
from bs4 import BeautifulSoup, NavigableString
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

BASE_URL = "https://www.asmadigames.com/innovation"
OUT_FILE = Path(__file__).parent / "cards.json"

CATEGORIES = {
    "Artifacts": 115,
    "Base": 115,
    "Cities": 115,
    "Echoes": 115,
    "Figures": 130,
    "Unseen": 115,
}

PREFIX = {
    "Artifacts": "A",
    "Base": "B",
    "Cities": "C",
    "Echoes": "E",
    "Figures": "F",
    "Unseen": "U",
}

MAX_WORKERS = 10


def card_id(category: str, n: int) -> str:
    return f"{PREFIX[category]}{n:03d}"


def extract_text_with_icons(tag) -> str:
    # Inline icon imgs already carry alt="[ICONNAME]" from the server
    parts = []
    for child in tag.children:
        if isinstance(child, NavigableString):
            parts.append(str(child))
        elif child.name == "img":
            parts.append(child.get("alt", ""))
        else:
            parts.append(child.get_text())
    return "".join(parts).strip()


def parse_card(html: str, cid: str) -> dict:
    soup = BeautifulSoup(html, "html.parser")

    # Name from card image inside .card-image-wrap
    wrap = soup.find(class_="card-image-wrap")
    card_img = wrap.find("img") if wrap else None
    name = card_img["alt"].strip() if card_img else ""

    # Set, color, age from badge spans
    set_tag = soup.find(class_="badge-set")
    color_tag = soup.find(class_="badge-color")
    age_tag = soup.find(class_="badge-value")
    set_name = set_tag.get_text().strip() if set_tag else ""
    color = color_tag.get_text().strip() if color_tag else ""
    age_text = age_tag.get_text().strip() if age_tag else ""
    m = re.search(r"(\d+)", age_text)
    age = int(m.group(1)) if m else 0

    # Dogma effects from .card-effects section
    effects = []
    effects_section = soup.find(class_="card-effects")
    if effects_section:
        for row in effects_section.find_all(class_="effect-row"):
            icon_div = row.find(class_="effect-icon")
            icon_img = icon_div.find("img") if icon_div else None
            icon_name = icon_img["alt"].strip() if icon_img else ""
            text_div = row.find(class_="effect-text")
            text = extract_text_with_icons(text_div) if text_div else ""
            effects.append({"icon": icon_name, "text": text})

    # Appendix (optional rules clarification) from .card-appendix section
    appendix = None
    appendix_section = soup.find(class_="card-appendix")
    if appendix_section:
        appendix_div = appendix_section.find(class_="appendix-text")
        if appendix_div:
            appendix = extract_text_with_icons(appendix_div)

    return {
        "id": cid,
        "name": name,
        "set": set_name,
        "color": color,
        "age": age,
        "effects": effects,
        "appendix": appendix,
    }


def fetch_card(category: str, n: int) -> tuple[str, dict | None]:
    cid = card_id(category, n)
    url = f"{BASE_URL}/?cardID={cid}"
    try:
        with urllib.request.urlopen(url, timeout=30) as resp:
            html = resp.read().decode("utf-8")
        return cid, parse_card(html, cid)
    except Exception as e:
        print(f"  FAILED {cid}: {e}")
        return cid, None


async def main():
    existing: dict = {}
    if OUT_FILE.exists():
        existing = json.loads(OUT_FILE.read_text())

    tasks = [
        (category, n)
        for category, count in CATEGORIES.items()
        for n in range(1, count + 1)
        if card_id(category, n) not in existing
    ]
    total_all = sum(CATEGORIES.values())
    skipped = total_all - len(tasks)
    print(f"Fetching {len(tasks)} cards ({skipped} already cached)...")

    results = dict(existing)
    loop = asyncio.get_running_loop()
    completed = 0
    failed = 0

    with ThreadPoolExecutor(max_workers=MAX_WORKERS) as executor:
        futures = [
            loop.run_in_executor(executor, fetch_card, category, n)
            for category, n in tasks
        ]
        for coro in asyncio.as_completed(futures):
            cid, data = await coro
            if data is not None:
                results[cid] = data
                completed += 1
            else:
                failed += 1
            done = completed + failed
            if done % 50 == 0 or done == len(tasks):
                print(f"  {done}/{len(tasks)} done ({failed} failed)")

    tmp = OUT_FILE.with_suffix(".tmp")
    tmp.write_text(json.dumps(results, indent=2, ensure_ascii=False, sort_keys=True))
    os.replace(tmp, OUT_FILE)

    print(f"\nFinished: {completed} succeeded, {failed} failed")
    print(f"Total cards in {OUT_FILE.name}: {len(results)}")


if __name__ == "__main__":
    asyncio.run(main())
