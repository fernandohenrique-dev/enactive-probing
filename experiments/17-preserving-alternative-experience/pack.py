"""Compress eight consecutive panels per shard and check every decompressed byte."""

import gzip
import sys
import time
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256

raw, dest = map(Path, sys.argv[1:3])
log = Path(sys.argv[3]) if len(sys.argv) > 3 else None
dest.mkdir(exist_ok=False)
names = "bits charge copies forks lives scores slots stats tables trace training windows".split()


def pack(pair):
    start, name = pair
    file = dest / f"{name}-{start:03}.csv.gz"
    raw_hash = sha256()
    with gzip.GzipFile(file, "wb", compresslevel=5, mtime=0) as out:
        for j in range(start, start + 8):
            with (raw / f"{j:03}-{name}.csv").open("rb") as f:
                header = f.readline()
                if j == start:
                    ref = header
                    raw_hash.update(header)
                    out.write(header)
                if not header.endswith(b"\n") or header != ref:
                    raise ValueError(name)
                while chunk := f.read(1 << 20):
                    raw_hash.update(chunk)
                    out.write(chunk)
    with gzip.open(file) as source:
        if sha256(source.read()).digest() != raw_hash.digest():
            raise ValueError(file)
    return file.name


with ThreadPoolExecutor(max_workers=3) as pool:
    tasks = []
    for i in range(0, 128, 8):
        while log:
            lines = log.read_text().splitlines()
            if any("panic" in s or "Error" in s for s in lines):
                raise RuntimeError("run aborted")
            if set(range(i + 8)) <= {
                int(s.split()[-1])
                for s in lines
                if s.startswith("Completed controller ")
            }:
                break
            time.sleep(2)
        tasks.extend(pool.submit(pack, (i, n)) for n in names)
    for t in tasks:
        print(t.result(), flush=True)
