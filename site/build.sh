#!/usr/bin/env bash
# Builds the English site into site/public/ and the Japanese site into site/public/ja/.
# SITE_URL only sets canonical links and the sitemap; links between pages are relative either way.
set -euo pipefail
cd "$(dirname "$0")"

export SITE_URL="${SITE_URL:-https://docs.amate.ai/idp/}"
export SITE_URL_JA="${SITE_URL%/}/ja/"

rm -rf public
# English first: its build cleans site_dir, which would remove public/ja/.
zensical build --strict -f mkdocs.en.yml
zensical build --strict -f mkdocs.ja.yml
# The requirements page is one self-contained HTML file built outside Zensical; copy it after both builds,
# adding the requirement details (requirements/data/details.json) and the non-functional requirements
# (requirements/data/nonfunctional.json) as two more views.
mkdir -p public/requirements
node requirements/details.ts --page requirements/index.html --out public/requirements/index.html
node requirements/nonfunctional.ts --page public/requirements/index.html --out public/requirements/index.html
# site.css keeps its name, and the host lets browsers cache it for hours; a content hash in the link makes a changed file load at once.
python3 - <<'PY'
import hashlib, pathlib
pub = pathlib.Path("public")
v = hashlib.sha256((pub / "assets/site.css").read_bytes()).hexdigest()[:10]
n = 0
for page in pub.rglob("*.html"):
    text = page.read_text(encoding="utf-8")
    new = text.replace('assets/site.css"', f'assets/site.css?v={v}"')
    if new != text:
        page.write_text(new, encoding="utf-8")
        n += 1
if n == 0:
    raise SystemExit("no page links assets/site.css")
print(f"site.css?v={v} in {n} pages")
PY
