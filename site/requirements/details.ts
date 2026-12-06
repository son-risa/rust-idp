// 要件詳細（data/details.json）を、7 覧の頁に「要件詳細」の切り替えとして足す。7 覧の頁（index.html）は README の「作り直し」の台本が作るので、
// ここでは手を入れず、site/build.sh が写すときに足す。
// 要件詳細を付けないと決めた行（data/no_detail.json）も、理由とともに末尾に並べる。
// node site/requirements/details.ts --page site/requirements/index.html --out site/public/requirements/index.html
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

type Json = Record<string, any>;
type Detail = { id: string; from: string[]; en: string; ja: string; no_row?: { en: string; ja: string } };

const HERE = dirname(fileURLToPath(import.meta.url));
const { values } = parseArgs({
  options: {
    page: { type: "string" },
    out: { type: "string" },
    lists: { type: "string", default: join(HERE, "data/lists.json") },
    details: { type: "string", default: join(HERE, "data/details.json") },
    "no-detail": { type: "string", default: join(HERE, "data/no_detail.json") },
  },
});
if (!values.page || !values.out) {
  process.stderr.write("usage: node site/requirements/details.ts --page <index.html> --out <index.html>\n");
  process.exit(2);
}
const L: Json = JSON.parse(readFileSync(values.lists!, "utf8"));
const RD: Detail[] = JSON.parse(readFileSync(values.details!, "utf8")).RD;
const ND: Array<{ id: string; ja: string; en: string }> = JSON.parse(readFileSync(values["no-detail"]!, "utf8")).ND;

// 7 覧の行の id → [頁の切り替えの名, 頁の中の id の頭, 行の名]。並びは頁の切り替えの順
const rows = new Map<string, [string, string, string]>();
for (const r of L.ROWS) rows.set(r.id, ["table", "op-", `${r.obj} / ${r.verb || r.type}`]);
for (const s of L.SCREENS) rows.set(s.id, ["screens", "sc-", s.name]);
for (const s of L.ST) rows.set(s.id, ["settings", "st-", s.name]);
for (const x of L.XS) rows.set(x.id, ["external", "x-", x.name]);
for (const x of L.XOR) rows.set(x.id, ["xops", "xo-", `${x.object} / ${x.verb}`]);
for (const t of L.DMR) rows.set(t.did, ["dmodel", "dm-", t.id]);

const esc = (s: string): string =>
  s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

const byRow = new Map<string, Detail[]>([...rows.keys()].map((id) => [id, []]));
const unlinked: Detail[] = [];
for (const d of RD) {
  const linked = d.from.filter((f) => rows.has(f));
  if (linked.length === 0) unlinked.push(d);
  for (const f of linked) byRow.get(f)!.push(d);
}

const seen = new Set<string>();
const item = (d: Detail, extra = ""): string => {
  // 1 つの文が複数の行に出るので、頁の中の id は最初の 1 回にだけ付ける
  const idAttr = seen.has(d.id) ? "" : ` id="rd-${d.id}"`;
  seen.add(d.id);
  const premises = d.from.filter((f) => f.startsWith("P-"));
  return (
    `<tr${idAttr}><td class="sid">${d.id}</td><td lang="ja">${esc(d.ja)}${extra}</td><td lang="en">${esc(d.en)}</td>` +
    `<td>${premises.map((p) => `<code>${esc(p)}</code>`).join(" ")}</td></tr>`
  );
};
const table = (body: string): string =>
  `<div class="tw"><table class="lt"><thead><tr><th>id</th><th>日本語</th><th>English</th><th>前提 (formal/premises.json)</th></tr></thead><tbody>${body}</tbody></table></div>`;

const groups: string[] = [];
for (const [id, list] of byRow) {
  if (list.length === 0) continue;
  const [view, prefix, name] = rows.get(id)!;
  groups.push(
    `<h2><a href="#${prefix}${id}" data-to="${view}" data-id="${prefix}${id}">${id}</a> ${esc(name)}</h2>` +
      table(list.map((d) => item(d)).join("")),
  );
}
if (unlinked.length) {
  groups.push(
    `<h2>7 覧の行に結ばないもの / Not tied to a row</h2>` +
      table(
        unlinked
          .map((d) =>
            item(d, d.no_row ? `<br><small>${esc(d.no_row.ja)} / <span lang="en">${esc(d.no_row.en)}</span></small>` : ""),
          )
          .join(""),
      ),
  );
}
if (ND.length) {
  const link = (id: string): string => {
    // 7 覧の行でなければ、非機能要件か手順の段（check.ts が実在を確かめる）
    const [view, prefix] = rows.get(id) ?? (id.startsWith("NF-") ? ["nonfunctional", "nf-"] : ["steps", "tj-"]);
    return `<a href="#${prefix}${id}" data-to="${view}" data-id="${prefix}${id}">${id}</a>`;
  };
  groups.push(
    `<h2>要件詳細を付けないと決めた行 / Rows decided to have no details（${ND.length}）</h2>` +
      `<div class="tw"><table class="lt"><thead><tr><th>id</th><th>理由</th><th>Reason</th></tr></thead><tbody>` +
      ND.map((n) => `<tr><td class="sid">${link(n.id)}</td><td lang="ja">${esc(n.ja)}</td><td lang="en">${esc(n.en)}</td></tr>`).join("") +
      `</tbody></table></div>`,
  );
}

const section =
  `<section id="rdv" class="lv" hidden>\n  <header>\n    <h1>要件詳細 / Requirement details</h1>\n` +
  `    <p class="lead">要件の 7 覧の行を細かく分けた、守るべき振る舞いです。7 覧の行ごとに、日本語と英語の文を並べます。1 つの文が複数の行を指すときは、それぞれの行に出します。全 ${RD.length} 件。</p>\n` +
  `    <p class="lead" lang="en">The behaviours to keep, broken down from the rows of the seven requirement lists. Each row lists its statements in Japanese and English; a statement tied to several rows appears under each of them. ${RD.length} in all.</p>\n` +
  `  </header>\n  ${groups.join("\n  ")}\n</section>\n` +
  `<script>\n  NAV.register("details", document.getElementById("rdv"), "rd-");\n</script>\n`;

let page = readFileSync(values.page!, "utf8");
const navEnd = page.indexOf("</nav>", page.indexOf('<nav class="vsw"'));
const start = page.indexOf("NAV.start(");
const startScript = page.lastIndexOf("<script>", start);
if (page.indexOf('<nav class="vsw"') < 0 || navEnd < 0 || start < 0 || startScript < 0) {
  process.stderr.write("the page has no view switcher or no NAV.start; the requirements page changed shape\n");
  process.exit(1);
}
page =
  page.slice(0, navEnd).replace(/\n$/, "") +
  `<button type="button" data-view-btn="details">要件詳細</button>\n` +
  page.slice(navEnd, startScript) +
  section +
  page.slice(startScript);
writeFileSync(values.out!, page);
process.stdout.write(`requirement details: ${RD.length} (${groups.length} groups)\n`);
