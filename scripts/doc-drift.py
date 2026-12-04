#!/usr/bin/env python3
"""サイトの頁ごとに、頁が最後に直された後でその頁の説明するコードを変えた commit を並べる。

頁と道の対応は site/doc-sources.json。出力は Markdown（CI では $GITHUB_STEP_SUMMARY へ）。
ずれがあっても 0 で終わる。対応表に無い頁、実在しない道、引けない reviewed があれば 1 で終わる。
走らせ方と直し方は docs/development.md。
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCES = ROOT / "site" / "doc-sources.json"
LANGS = ("en", "ja")


def git(*args):
    return subprocess.run(
        ["git", "-C", str(ROOT), *args], check=True, capture_output=True, text=True
    ).stdout.strip()


def is_ancestor(a, b):
    return (
        subprocess.run(
            ["git", "-C", str(ROOT), "merge-base", "--is-ancestor", a, b]
        ).returncode
        == 0
    )


def commit_info(sha):
    return git("show", "-s", "--format=%h %cs", sha)


def older(a, b):
    if is_ancestor(a, b):
        return a
    if is_ancestor(b, a):
        return b
    # 枝が分かれているときは commit の日時で決める
    return min(a, b, key=lambda s: int(git("show", "-s", "--format=%ct", s)))


def site_pages():
    pages = set()
    for lang in LANGS:
        base = ROOT / "site" / lang
        for md in base.rglob("*.md"):
            pages.add(md.relative_to(base).with_suffix("").as_posix())
    return pages


def main():
    config = json.loads(SOURCES.read_text())["pages"]
    errors = []

    pages = site_pages()
    for page in sorted(pages - config.keys()):
        errors.append(f"{page}: site/doc-sources.json に無い")
    for page in sorted(config.keys() - pages):
        errors.append(f"{page}: site/en にも site/ja にも頁が無い")

    for page, entry in sorted(config.items()):
        for path in entry["sources"]:
            if not (ROOT / path).exists():
                errors.append(f"{page}: 道 {path} が実在しない")
        if not entry["sources"] and not entry.get("reason"):
            errors.append(f"{page}: sources が空なのに reason が無い")
        reviewed = entry.get("reviewed")
        if reviewed:
            try:
                git("rev-parse", "--verify", "--quiet", f"{reviewed}^{{commit}}")
            except subprocess.CalledProcessError:
                errors.append(f"{page}: reviewed {reviewed} が commit として引けない")

    if errors:
        print("## doc-drift: site/doc-sources.json の誤り\n")
        for e in errors:
            print(f"- {e}")
        return 1

    rows = []
    details = []
    for page, entry in sorted(config.items()):
        files = [f"site/{lang}/{page}.md" for lang in LANGS]
        lasts = [git("log", "-1", "--format=%H", "--", f) for f in files if (ROOT / f).exists()]
        page_base = lasts[0] if len(lasts) == 1 else older(*lasts)
        reviewed = entry.get("reviewed")

        if reviewed and not is_ancestor(reviewed, page_base):
            base_label = f"reviewed {commit_info(reviewed)}"
        else:
            base_label = f"頁 {commit_info(page_base)}"

        if not entry["sources"]:
            rows.append(f"| {page} | {base_label} | 対象外 |")
            details.append(f"### {page}\n\n対象外: {entry['reason']}\n")
            continue

        # 頁の最後の commit からも reviewed からも届かない commit だけを数える
        excludes = [f"^{page_base}"] + ([f"^{reviewed}"] if reviewed else [])
        log = git(
            "log", "--no-merges", "--format=%h%x09%cs%x09%s",
            "HEAD", *excludes, "--", *entry["sources"],
        )
        commits = [line.split("\t", 2) for line in log.splitlines() if line]
        rows.append(f"| {page} | {base_label} | {len(commits)} |")
        if commits:
            lines = [f"### {page}（基準 {base_label}）\n"]
            lines += [f"- `{sha}` {date} {subject}" for sha, date, subject in commits]
            details.append("\n".join(lines) + "\n")

    print("## doc-drift: 頁の後に変わったコード\n")
    print("| 頁 | 基準 | その後のコードの commit |")
    print("| --- | --- | --- |")
    print("\n".join(rows))
    print()
    print("\n".join(details))
    return 0


if __name__ == "__main__":
    sys.exit(main())
