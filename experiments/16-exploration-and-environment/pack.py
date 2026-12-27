"""Archive complete panels deterministically. Optional third argument is the live CLI log."""

import gzip
import shutil
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

raw, destination = map(Path, sys.argv[1:3])
log = Path(sys.argv[3]) if len(sys.argv) > 3 else None
destination.mkdir(exist_ok=False)


def pack(name, start, width):
    key = name if width == 128 else f"{name}-{start:03}"
    with gzip.GzipFile(
        destination / f"{key}.csv.gz", "wb", compresslevel=5, mtime=0
    ) as out:
        for i in range(start, start + width):
            with (raw / f"{i:03}-{name}.csv").open("rb") as source:
                header = source.readline()
                if i == start:
                    ref = header
                    out.write(header)
                assert ref == header and header.endswith(b"\n")
                shutil.copyfileobj(source, out, 1024 * 1024)


with ThreadPoolExecutor(max_workers=3) as pool:
    tasks = []
    for stop in range(8, 129, 8):
        if log:
            while True:
                lines = log.read_text().splitlines()
                if any("panic" in line or "Error" in line for line in lines):
                    raise RuntimeError("Collection failed")
                if set(range(stop)) <= {
                    int(s.split()[-1])
                    for s in lines
                    if s.startswith("Completed controller ")
                }:
                    break
                time.sleep(2)
        for name in (
            "training",
            "tables",
            "lives",
            "slots",
            "scores",
            "forks",
            "ledger",
            "copies",
            "reasons",
            "trace",
        ):
            width = (
                8
                if name == "trace"
                else (128 if name in ("training", "tables") else 32)
            )
            if stop % width == 0:
                tasks.append(pool.submit(pack, name, stop - width, width))
    for task in tasks:
        task.result()
