"""Split the Stage 13 CLI stream into deterministic, per-policy gzip archives."""

from contextlib import ExitStack
from pathlib import Path
import gzip
import subprocess
import sys

out = Path(sys.argv[1])
out.mkdir(exist_ok=False)
binary = Path(__file__).resolve().parents[2] / "target/release/embodied-mind-rust"
for name, flags in [
    ("scores", []),
    ("online", ["--acquisition"]),
    ("matched", ["--diagnostics"]),
]:
    with ExitStack() as stack:

        def archive(key):
            return stack.enter_context(gzip.GzipFile(out / key, "wb", mtime=0))

        streams = {
            p: archive(f"{p.decode()}-{name}.csv.gz") for p in (b"R", b"S", b"C")
        }
        if not flags:
            ledger = archive("slots.csv.gz")
        proc = stack.enter_context(
            subprocess.Popen([binary, "--stage", "13", *flags], stdout=subprocess.PIPE)
        )
        header = next(proc.stdout).split(b",", 1)[1]
        if not flags:
            *prefix, header = header.split(b",", 12)
            ledger.write(b"policy,root,branch," + b",".join(prefix) + b"\n")
        for stream in streams.values():
            stream.write(header)
        for row in proc.stdout:
            policy, line = row.split(b",", 1)
            if not flags:
                *prefix, line = line.split(b",", 12)
                if prefix[0]:
                    root, _, _, branch, _ = line.split(b",", 4)
                    ledger.write(b",".join([policy, root, branch, *prefix]) + b"\n")
            streams[policy].write(line)
        if proc.wait():
            raise RuntimeError(f"Failed during {name}")
