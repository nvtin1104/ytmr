"""Collect redistribution notices for the Linux dependency graph."""
from collections import defaultdict
import json
from pathlib import Path
import shutil
import subprocess
import sys


def run(*args):
    return subprocess.check_output(args, text=True).strip()


out = Path(sys.argv[1])
rust = Path(run("rustc", "--print", "sysroot"))
shutil.copyfile(rust / "share/doc/rust/COPYRIGHT-library.html", out / "RUST-LIBRARY.html")
metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1",
                          "--filter-platform", "x86_64-unknown-linux-gnu"))
linked = run("cargo", "tree", "--locked", "--workspace", "-e", "normal,no-proc-macro",
             "--prefix", "none", "--format", "{p}")
names = {" ".join(line.split()[:2]) for line in linked.splitlines()}
rows = ["YM Wrap · GPL-3.0-only (see copyright). Rust notices: RUST-LIBRARY.html."]
notices = defaultdict(list)
missing = []
for package in metadata["packages"]:
    name = f"{package['name']} v{package['version']}"
    if not package["source"] or name not in names:
        continue
    rows.append(f"{name} · {package['license']} · {package['repository'] or ''}")
    if (package["license"] or "").startswith("GPL-3.0-only OR LicenseRef-Slint"):
        continue
    directory = Path(package["manifest_path"]).parent
    files = [p for p in directory.rglob("*")
             if p.is_file() and p.suffix not in (".html", ".rs")
             and not {"test", "tests"}.intersection(p.relative_to(directory).parts)
             and (p.parent.name == "LICENSES" or p.name.lower().startswith(
                 ("license", "licence", "copying", "notice", "copyright", "unlicense")))]
    if not files:
        files = [p for p in Path("packaging/licenses").glob("*.txt")
                 if package["name"].startswith(p.stem)]
    if not files:
        missing.append(name)
    for file in sorted(files):
        text = file.read_text(encoding="utf-8-sig", errors="replace").strip()
        if name not in notices[text]:
            notices[text].append(name)
if missing:
    sys.exit(f"Missing license text for {missing}")
for text, packages in notices.items():
    rows.append("\n" + ", ".join(packages) + "\n\n" + text)
(out / "THIRD-PARTY.txt").write_text("\n".join(rows) + "\n", encoding="utf-8")
