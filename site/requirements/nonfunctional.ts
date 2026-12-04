// 非機能要件リスト（data/nonfunctional.json）を、要件一覧の頁に「非機能要件」の切り替えとして足す。details.ts と同じく、
// index.html そのものには手を入れず、site/build.sh が写すときに足す。
// node site/requirements/nonfunctional.ts --page site/public/requirements/index.html --out site/public/requirements/index.html
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

type Json = Record<string, any>;
type Verify = { how: "ci" | "test" | "manual"; ref?: string };
type Nf = { id: string; kind: string; ipa: string[]; en: string; ja: string; verify: Verify[]; links: string[] };

const HERE = dirname(fileURLToPath(import.meta.url));
const { values } = parseArgs({
  options: {
    page: { type: "string" },
    out: { type: "string" },
    lists: { type: "string", default: join(HERE, "data/lists.json") },
    nonfunctional: { type: "string", default: join(HERE, "data/nonfunctional.json") },
  },
});
if (!values.page || !values.out) {
  process.stderr.write("usage: node site/requirements/nonfunctional.ts --page <index.html> --out <index.html>\n");
  process.exit(2);
}
const L: Json = JSON.parse(readFileSync(values.lists!, "utf8"));
const NF: Nf[] = JSON.parse(readFileSync(values.nonfunctional!, "utf8")).NF;

// 結びの id → [頁の切り替えの名, 頁の中の id の頭]
const views = new Map<string, [string, string]>();
for (const r of L.ROWS) views.set(r.id, ["table", "op-"]);
for (const s of L.SCREENS) views.set(s.id, ["screens", "sc-"]);
for (const s of L.ST) views.set(s.id, ["settings", "st-"]);
for (const x of L.XS) views.set(x.id, ["external", "x-"]);
for (const x of L.XOR) views.set(x.id, ["xops", "xo-"]);
for (const t of L.DMR) views.set(t.did, ["dmodel", "dm-"]);
for (const n of NF) views.set(n.id, ["nonfunctional", "nf-"]);

const esc = (s: string): string =>
  s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

const KINDS: Array<[string, string, string]> = [
  ["level", "水準", "Levels"],
  ["list", "一覧", "Lists"],
  ["assurance", "保証", "Assurance"],
];
const HOW: Record<string, string> = { ci: "CI の照らし / CI check", test: "試験 / tests", manual: "手で確かめる / by hand" };

const link = (id: string): string => {
  if (id.startsWith("RD-")) return `<a href="#rd-${id}" data-to="details" data-id="rd-${id}">${id}</a>`;
  const v = views.get(id);
  return v ? `<a href="#${v[1]}${id}" data-to="${v[0]}" data-id="${v[1]}${id}">${id}</a>` : esc(id);
};
const row = (n: Nf): string =>
  `<tr id="nf-${n.id}"><td class="sid">${n.id}</td><td lang="ja">${esc(n.ja)}</td><td lang="en">${esc(n.en)}</td>` +
  `<td>${n.ipa.map((no) => `<code>${esc(no)}</code>`).join(" ")}</td>` +
  `<td>${n.verify.map((v) => esc(HOW[v.how] ?? v.how) + (v.ref ? ` <code>${esc(v.ref)}</code>` : "")).join("<br>")}</td>` +
  `<td>${n.links.map(link).join(" ")}</td></tr>`;

const groups = KINDS.map(([k, ja, en]) => {
  const list = NF.filter((n) => n.kind === k);
  return (
    `<h2>${ja} / ${en}（${list.length}）</h2>` +
    `<div class="tw"><table class="lt"><thead><tr><th>id</th><th>日本語</th><th>English</th><th>IPA</th><th>確かめ方 / How it is checked</th><th>結び / Tied to</th></tr></thead>` +
    `<tbody>${list.map(row).join("")}</tbody></table></div>`
  );
});

const section =
  `<section id="nfv" class="lv" hidden>\n  <header>\n    <h1>非機能要件リスト / Non-functional requirements list</h1>\n` +
  `    <p class="lead">要件一覧は、要件 7 覧とこの非機能要件リストからなります。非機能要件リストは 7 覧の外にある別の一覧で、7 覧の行にならない要件を置きます。水準は目標の値、一覧は備えるものの並び、保証は守れていることを示す確かめです。IPA の欄は、IPA の非機能要求グレード 2018 のどの項目に当たるかの項番です。全 ${NF.length} 件。</p>\n` +
  `    <p class="lead" lang="en">The requirements consist of the seven lists and this non-functional requirements list. It is a separate list outside the seven lists and holds requirements that are not rows of them. A level is a target value, a list is a set of things to support, and an assurance is a check that shows a requirement is met. The IPA column gives the item numbers of the IPA Non-Functional Requirements Grade 2018 that each one answers. ${NF.length} in all.</p>\n` +
  `  </header>\n  ${groups.join("\n  ")}\n</section>\n` +
  `<script>\n  NAV.register("nonfunctional", document.getElementById("nfv"), "nf-");\n</script>\n`;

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
  `<button type="button" data-view-btn="nonfunctional">非機能要件</button>\n` +
  page.slice(navEnd, startScript) +
  section +
  page.slice(startScript);
writeFileSync(values.out!, page);
process.stdout.write(`non-functional requirements: ${NF.length}\n`);
