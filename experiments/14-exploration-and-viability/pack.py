"""Combine complete controller panels into deterministic compressed archives."""

import gzip
import shutil
import sys
from pathlib import Path

raw, destination = map(Path, sys.argv[1:])
destination.mkdir(exist_ok=False)
for name in ("training", "tables", "lives", "slots", "scores", "forks", "trace"):
    width = 32 if name in ("lives", "slots", "scores") else 128
    for start in range(0, 128, width):
        key = name if width == 128 else f"{name}-{start:03}"
        with gzip.GzipFile(
            destination / f"{key}.csv.gz", "wb", compresslevel=6, mtime=0
        ) as out:
            for i in range(start, start + width):
                with (raw / f"{i:03}-{name}.csv").open("rb") as source:
                    header = source.readline()
                    if i == start:
                        ref = header
                        out.write(header)
                    assert ref == header and header.endswith(b"\n")
                    shutil.copyfileobj(source, out)
