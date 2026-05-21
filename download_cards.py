import asyncio
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

BASE_URL = "https://www.asmadigames.com/innovation/images/cards"
OUT_DIR = Path(__file__).parent / "images" / "cards"

CATEGORIES = {
    "Artifacts": 115,
    "Base": 115,
    "Cities": 115,
    "Echoes": 115,
    "Figures": 130,
    "Unseen": 115,
}

MAX_WORKERS = 10


def download_file(category: str, n: int) -> tuple[str, bool]:
    filename = f"{category}{n}.png"
    dest = OUT_DIR / category / filename
    if dest.exists() and dest.stat().st_size > 0:
        return filename, True  # already have it
    url = f"{BASE_URL}/{filename}"
    try:
        urllib.request.urlretrieve(url, dest)
        return filename, True
    except Exception as e:
        print(f"  FAILED {filename}: {e}")
        return filename, False


async def main():
    for category in CATEGORIES:
        (OUT_DIR / category).mkdir(parents=True, exist_ok=True)

    tasks = [
        (category, n)
        for category, count in CATEGORIES.items()
        for n in range(1, count + 1)
    ]
    total = len(tasks)
    print(f"Downloading {total} images with {MAX_WORKERS} workers...")

    loop = asyncio.get_running_loop()
    completed = 0
    failed = 0

    with ThreadPoolExecutor(max_workers=MAX_WORKERS) as executor:
        futures = [
            loop.run_in_executor(executor, download_file, category, n)
            for category, n in tasks
        ]
        for coro in asyncio.as_completed(futures):
            filename, ok = await coro
            if ok:
                completed += 1
            else:
                failed += 1
            done = completed + failed
            if done % 50 == 0 or done == total:
                print(f"  {done}/{total} done ({failed} failed)")

    print(f"\nFinished: {completed} succeeded, {failed} failed")


if __name__ == "__main__":
    asyncio.run(main())
