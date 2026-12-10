// 7 覧のデータを確かめる。食い違いが 1 つでもあれば 1 で終わる。
// node site/requirements/check.ts [--lists data/lists.json] [--steps data/steps.json] [--config data/config.json] [--routes docs/routes.md]
//   [--details data/details.json] [--premises formal/premises.json] [--nonfunctional data/nonfunctional.json] [--no-detail data/no_detail.json]
//   [--place-text data/place_text.json]
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

type Json = Record<string, any>;

const HERE = dirname(fileURLToPath(import.meta.url));
const { values } = parseArgs({
  options: {
    lists: { type: "string", default: join(HERE, "data/lists.json") },
    steps: { type: "string", default: join(HERE, "data/steps.json") },
    config: { type: "string", default: join(HERE, "data/config.json") },
    routes: { type: "string", default: join(HERE, "../../docs/routes.md") },
    details: { type: "string", default: join(HERE, "data/details.json") },
    premises: { type: "string", default: join(HERE, "../../formal/premises.json") },
    nonfunctional: { type: "string", default: join(HERE, "data/nonfunctional.json") },
    "no-detail": { type: "string", default: join(HERE, "data/no_detail.json") },
    "place-text": { type: "string", default: join(HERE, "data/place_text.json") },
  },
});
const read = (f: string): any => JSON.parse(readFileSync(f, "utf8"));
const L: Json = read(values.lists!);
const TJ: Json[] = read(values.steps!);
const CFG: Json = read(values.config!);
const RD: Json[] = read(values.details!).RD;
const PREMISES: Json[] = read(values.premises!);

const errors: string[] = [];
const fail = (msg: string): void => {
  errors.push(msg);
};
const unique = (name: string, ids: string[]): Set<string> => {
  const seen = new Set<string>();
  for (const id of ids) {
    if (seen.has(id)) fail(`${name}: ${id} が 2 度ある`);
    seen.add(id);
  }
  return seen;
};
const mustHave = (where: string, set: Set<string>, id: string, what: string): void => {
  if (!set.has(id)) fail(`${where}: ${what} ${id} が無い`);
};

const ROWS: Json[] = L.ROWS;
const ops = unique("ROWS", ROWS.map((r) => r.id));
const screens = unique("SCREENS", L.SCREENS.map((s: Json) => s.id));
const settings = unique("ST", L.ST.map((s: Json) => s.id));
const settingNames = unique("ST の名", L.ST.map((s: Json) => s.name));
const systems = unique("XS", L.XS.map((x: Json) => x.id));
const xops = unique("XOR", L.XOR.map((x: Json) => x.id));
const tables = unique("DMR の名", L.DMR.map((t: Json) => t.id));
const dids = unique("DMR の id", L.DMR.map((t: Json) => t.did));
const didOf = new Map<string, string>(L.DMR.map((t: Json) => [t.id, t.did]));
const pids = new Set<string>(ROWS.flatMap((r) => r.children.map((_: Json, i: number) => `${r.id}#${i + 1}`)));

// 1. docs/routes.md の経路が、子の行の route にちょうど 1 回ずつ在る
const routeKey = (place: string, method: string, path: string): string => `${place} ${method} ${path}`;
const listed = readFileSync(values.routes!, "utf8")
  .split("\n")
  .map((line) => line.match(/^\| (base|top|fido) \| ([A-Z]+) \| `([^`]+)` \|/))
  .filter((m): m is RegExpMatchArray => m !== null)
  .map((m) => routeKey(m[1]!, m[2]!, m[3]!));
const listedSet = unique("routes.md", listed);
const used = new Map<string, number>();
for (const r of ROWS) {
  for (const c of r.children) {
    if (!c.route) continue;
    const k = routeKey(c.route.place, c.route.method, c.route.path);
    used.set(k, (used.get(k) ?? 0) + 1);
    if (!listedSet.has(k)) fail(`${r.id}: 経路 ${k} が routes.md に無い`);
  }
}
for (const k of listed) {
  const n = used.get(k) ?? 0;
  if (n !== 1) fail(`routes.md の ${k} が子の行に ${n} 回ある`);
}

// 2. 権限のマス
const CELLS = new Set(["可", "断", "条件つき", "該当しない", "口無し", "未確認", "入口で違う"]);
const count = CFG.actors.reduce((n: number, a: Json) => n + (a.relations ? CFG.relations.length : 1), 0);
for (const r of ROWS) {
  const rc: string[] | undefined = r.cells;
  if (rc && rc.length !== count) fail(`${r.id}: マスが ${rc.length} 個（${count} 個のはず）`);
  for (const v of rc ?? []) if (!CELLS.has(v)) fail(`${r.id}: マスの値 ${v}`);
  if (!rc && r.children.some((c: Json) => c.cells)) fail(`${r.id}: 親にマスが無いのに子にある`);
  for (const [i, c] of r.children.entries()) {
    if (!c.cells) continue;
    if (!Array.isArray(c.show)) fail(`${r.id}#${i + 1}: cells があるのに show が無い（頁が落ちる）`);
    if (c.cells.length !== count) fail(`${r.id}#${i + 1}: マスが ${c.cells.length} 個`);
    c.cells.forEach((v: string, j: number) => {
      if (!CELLS.has(v)) fail(`${r.id}#${i + 1}: マスの値 ${v}`);
      if (rc && rc[j] !== "入口で違う" && rc[j] !== v) fail(`${r.id}#${i + 1}: ${j} 番のマスが親（${rc[j]}）と違う（${v}）`);
    });
  }
}

// 3. 結び
for (const s of L.SCREENS) {
  for (const o of s.ops ?? []) mustHave(`画面 ${s.id}`, ops, o, "操作");
  for (const o of s.opens ?? []) mustHave(`画面 ${s.id}`, screens, o, "画面");
  if (s.parent) mustHave(`画面 ${s.id}`, screens, s.parent, "親の画面");
  if (s.kind === "メニュー" && !s.dest?.at) fail(`画面 ${s.id}: メニューの dest に at が無い（頁に undefined と出る）`);
}
for (const x of L.XO.not_listed ?? []) {
  for (const k of ["entry", "why", "at"]) if (!x[k]) fail(`XO.not_listed ${x.at}: ${k} が無い（頁に undefined と出る）`);
}
for (const [k, list] of Object.entries(L.CHECK as Record<string, Json[]>)) {
  for (const x of list) {
    if (x.op) mustHave(`CHECK.${k}`, ops, x.op, "操作");
    if (x.screen) mustHave(`CHECK.${k}`, screens, x.screen, "画面");
  }
}
if (JSON.stringify([...Object.keys(L.SCL)].sort()) !== JSON.stringify([...settings].sort()))
  fail("SCL の鍵が ST の id と揃わない（頁が落ちる）");
for (const [pid, ids] of Object.entries(L.GATE as Record<string, string[]>)) {
  mustHave("GATE", pids, pid, "子の行");
  for (const id of ids) mustHave(`GATE ${pid}`, settings, id, "設定");
}
for (const id of Object.keys(L.GN)) mustHave("GN", settings, id, "設定");
for (const x of L.XS) {
  for (const n of x.settings) mustHave(`XS ${x.id}`, settingNames, n, "設定の名");
}
for (const x of L.XOR) {
  mustHave(`XOR ${x.id}`, systems, x.system, "外部システム");
  for (const o of x.a_ops) mustHave(`XOR ${x.id}`, ops, o, "操作");
}
// OPEXT・XS.parents は assemble.ts が XOR.a_ops から導くので、揃いは見ない（GPID・DMOP.o・m も同じ）
for (const t of L.DMR) {
  for (const rel of t.rels) for (const to of rel.to.split("|")) mustHave(`DMR ${t.id} の rels`, tables, to, "表");
}
for (const [o, list] of Object.entries(L.OPDM as Record<string, Array<[string, string, number]>>)) {
  mustHave("OPDM", ops, o, "操作");
  for (const [did, name] of list) {
    mustHave(`OPDM ${o}`, dids, did, "表の id");
    if (didOf.get(name) !== did) fail(`OPDM ${o}: ${did} と ${name} が合わない`);
    const u = L.DMOP[name];
    if (!u) continue;
    if (u.x) fail(`OPDM ${o}: 横断の表 ${name} を名指す`);
  }
}
if (JSON.stringify(Object.keys(L.DMOP).sort()) !== JSON.stringify([...tables].sort())) fail("DMOP の鍵が DMR の表と揃わない");
for (const [name, u] of Object.entries(L.DMOP as Record<string, Json>)) {
  for (const o of [...u.o, ...u.m]) mustHave(`DMOP ${name}`, ops, o, "操作");
}

// 4. 手順の結び（台本の build も確かめるが、頁を作る前に分かるようここでも見る）
const goals = unique("TJ", TJ.map((g) => g.id));
const known: Record<string, Set<string>> = { ops, screens, settings, ext: systems, xops, dm: dids };
const stepIds = unique("TJ の段", TJ.flatMap((g) => g.steps.map((s: Json) => s.id)));
for (const g of TJ) {
  if (g.checked === undefined || g.source === undefined) fail(`${g.id}: checked と source が要る（頁に undefined と出る）`);
  for (const n of g.needs ?? []) mustHave(g.id, goals, n, "前提の目的");
  for (const s of g.steps) for (const [k, set] of Object.entries(known)) for (const id of s[k]) mustHave(s.id, set, id, k);
}

// 5. 要件詳細。from は 7 覧の行の id か、formal/premises.json の前提（P-X、同じ id が別のモデルにも在るものは P-X(モデル)）
// 7 覧の行を 1 つも指さない件は、no_row に理由が要る。理由つきの件が増えたら赤にして、足してよいかを人が見る
const NO_ROW_MAX = 1;
const RD_ID = /^RD-[1-9][0-9]*$/;
const rows7 = new Set([...ops, ...screens, ...settings, ...systems, ...xops, ...dids]);
const premiseKeys = new Set(PREMISES.flatMap((p) => [p.id, `${p.id}(${p.model.replace(/\.spthy$/, "")})`]));
unique("要件詳細", RD.map((d) => d.id));
let noRow = 0;
for (const d of RD) {
  if (!RD_ID.test(d.id)) fail(`要件詳細 ${d.id}: id の形が RD-<数> でない`);
  for (const lang of ["en", "ja"]) if (typeof d[lang] !== "string" || !d[lang].trim()) fail(`要件詳細 ${d.id}: ${lang} の文が無い`);
  const from: string[] = d.from ?? [];
  for (const f of from) {
    if (f.startsWith("P-")) mustHave(`要件詳細 ${d.id}`, premiseKeys, f, "前提");
    else mustHave(`要件詳細 ${d.id}`, rows7, f, "7 覧の行");
  }
  const hasRow = from.some((f) => rows7.has(f));
  if (d.no_row === undefined) {
    if (!hasRow) fail(`要件詳細 ${d.id}: 7 覧の行を指さず、no_row の理由も無い`);
    continue;
  }
  noRow++;
  if (hasRow) fail(`要件詳細 ${d.id}: 7 覧の行を指すのに no_row がある`);
  for (const lang of ["en", "ja"]) if (typeof d.no_row[lang] !== "string" || !d.no_row[lang].trim()) fail(`要件詳細 ${d.id}: no_row の ${lang} が無い`);
}
if (noRow > NO_ROW_MAX) fail(`要件詳細: 7 覧の行を指さない件が ${noRow} 件（上限 ${NO_ROW_MAX}）`);

// 6. 非機能要件。結びは 7 覧の行・要件詳細・ほかの非機能要件の id。確かめ方の参照は repo の file か「workflow の file#job」で、
// 試験（test）は試験を走らせる workflow の job だけを指す
const ROOT = join(HERE, "../..");
const NF: Json[] = read(values.nonfunctional!).NF;
const NF_ID = /^NF-[1-9][0-9]*$/;
const IPA_NO = /^[A-F]\.[1-9][0-9]*\.[1-9][0-9]*\.[1-9][0-9]*$/;
const NF_KINDS = new Set(["level", "list", "assurance"]);
const NF_HOWS = new Set(["ci", "test", "manual"]);
const nfIds = unique("非機能要件", NF.map((n) => n.id));
const nfTargets = new Set([...rows7, ...RD.map((d) => d.id), ...nfIds]);
const refExists = (where: string, ref: string, how: string): void => {
  const [path, job] = ref.split("#");
  let text: string;
  try {
    text = readFileSync(join(ROOT, path!), "utf8");
  } catch {
    fail(`${where}: 確かめ方の ${path} が無い`);
    return;
  }
  const workflow = path!.startsWith(".github/workflows/");
  if (how === "test" && (!workflow || !job)) fail(`${where}: 試験の確かめ方は workflow の job を指す（${ref}）`);
  if (job !== undefined) {
    if (!workflow) fail(`${where}: #job は workflow の file にだけ付ける（${ref}）`);
    else if (!text.split("\n").includes(`  ${job}:`)) fail(`${where}: ${path} に job ${job} が無い`);
  }
};
for (const n of NF) {
  const w = `非機能要件 ${n.id}`;
  if (!NF_ID.test(n.id)) fail(`${w}: id の形が NF-<数> でない`);
  if (!NF_KINDS.has(n.kind)) fail(`${w}: 種類 ${n.kind}`);
  for (const lang of ["en", "ja"]) if (typeof n[lang] !== "string" || !n[lang].trim()) fail(`${w}: ${lang} の文が無い`);
  if (!Array.isArray(n.ipa)) fail(`${w}: ipa が配列でない`);
  else {
    for (const no of n.ipa) if (!IPA_NO.test(no)) fail(`${w}: IPA の項番 ${no} の形が違う`);
    if (new Set(n.ipa).size !== n.ipa.length) fail(`${w}: IPA の項番が重なる`);
  }
  if (!Array.isArray(n.verify) || n.verify.length === 0) fail(`${w}: 確かめ方が無い`);
  for (const v of n.verify ?? []) {
    if (!NF_HOWS.has(v.how)) fail(`${w}: 確かめ方の種類 ${v.how}`);
    if (v.ref === undefined) {
      if (v.how !== "manual") fail(`${w}: ${v.how} の確かめ方に ref が無い`);
    } else refExists(w, v.ref, v.how);
  }
  for (const l of n.links ?? []) {
    if (l === n.id) fail(`${w}: 自分を結ぶ`);
    else mustHave(w, nfTargets, l, "結び");
  }
}

// 7. 要件詳細を付けないと決めた行。id は 7 覧の行（手順の段を含む）か非機能要件で、理由を英日で持ち、その行を from に持つ要件詳細が無い
const ND: Json[] = read(values["no-detail"]!).ND;
const fromOf = new Set(RD.flatMap((d) => d.from ?? []));
unique("要件詳細を付けない行", ND.map((n) => n.id));
for (const n of ND) {
  const w = `要件詳細を付けない行 ${n.id}`;
  if (!rows7.has(n.id) && !stepIds.has(n.id) && !nfIds.has(n.id)) fail(`${w}: 7 覧の行にも非機能要件にも無い`);
  if (fromOf.has(n.id)) fail(`${w}: この行を from に持つ要件詳細がある`);
  for (const lang of ["en", "ja"]) if (typeof n[lang] !== "string" || !n[lang].trim()) fail(`${w}: ${lang} の理由が無い`);
}

// 8. 実装の在処。7 覧の元の file の at・file・e・reader・tool の欄に書いた repo の file（根からの道。:行 か :行-行 を付け、
// 「, 行」で続けてよい）が在り、行がその file の行数に収まる。頁に載らない outside の要素の at も見る。why・notes など文の欄は見ない
const PLACE_KEYS = new Set(["at", "file", "e", "reader", "tool"]);
const PLACE_REF =
  /(?<![\w./{}-])((?:[\w.-]+\/)*(?:[\w-]+\.(?:rs|toml|ya?ml|json|ts|mjs|sh|md|html|py)|Dockerfile))(?![\w.-])(?::(\d+(?:-\d+)?(?:, ?\d+(?:-\d+)?)*))?/g;
const fileLines = new Map<string, string[] | null>();
const textOf = (path: string): string[] | null => {
  if (!fileLines.has(path)) {
    try {
      fileLines.set(path, readFileSync(join(ROOT, path), "utf8").replace(/\n$/, "").split("\n"));
    } catch {
      fileLines.set(path, null);
    }
  }
  return fileLines.get(path)!;
};
const linesOf = (path: string): number | null => textOf(path)?.length ?? null;
let places = 0;
const placeCheck = (where: string, text: string): void => {
  for (const m of text.matchAll(PLACE_REF)) {
    places++;
    const [ref, path, lines] = m;
    const n = linesOf(path!);
    if (n === null) fail(`${where}: 在処 ${ref} の file が無い`);
    else
      for (const span of lines ? lines.split(/, ?/) : []) {
        const [from, to = from] = span.split("-").map(Number);
        if (from! < 1 || to! < from! || to! > n) fail(`${where}: 在処 ${ref} の行 ${span} が file（${n} 行）に収まらない`);
      }
  }
};
const walkPlaces = (x: unknown, where: string): void => {
  if (Array.isArray(x)) x.forEach((v, i) => walkPlaces(v, `${where}[${i}]`));
  else if (x && typeof x === "object") {
    const o = x as Json;
    const w = typeof o.id === "string" ? `${where} ${o.id}` : where;
    for (const [k, v] of Object.entries(o)) {
      if (PLACE_KEYS.has(k)) for (const t of [v].flat()) if (typeof t === "string") placeCheck(`${w}.${k}`, t);
      walkPlaces(v, `${w}.${k}`);
    }
  }
};
for (const f of ["rows.json", "screens.json", "settings.json", "external.json", "dmodel.json"]) {
  walkPlaces(read(join(dirname(values.lists!), f)), f);
}
if (places === 0) fail("7 覧の元の file から在処が 1 つも読めない");

// 9. 在処の始まりの行の字面。8 は file と行数しか見ないので、code に行が足されて在処が別の関数を指しても緑のまま。
// 7 覧の元の file・steps・config の全部の欄（文の欄も）に書いた「道:行」の範囲ごとに、始まりの行の字面（前後の空白を除き
// 先頭 TEXT_MAX 字）を data/place_text.json に「道:行」の鍵で持ち、いまの file のその行と比べる。違えば、在処を今の行に
// 直してから place_text.json の鍵と字面を直す（字面だけ写し直すと、ずれた在処を緑にしてしまう）。
const TEXT_MAX = 120;
const PLACE_TEXT: Record<string, string> = read(values["place-text"]!);
const textChecked = new Set<string>();
const placeTextCheck = (where: string, text: string): void => {
  for (const [, path, lines] of text.matchAll(PLACE_REF)) {
    const src = textOf(path!);
    if (!lines || !src) continue;
    for (const span of lines.split(/, ?/)) {
      const from = Number(span.split("-")[0]);
      const key = `${path}:${from}`;
      textChecked.add(key);
      const now = src[from - 1]?.trim().slice(0, TEXT_MAX);
      if (now === undefined) continue;
      if (!(key in PLACE_TEXT)) fail(`${where}: 在処 ${key} の字面が place_text.json に無い（いまの字面 ${JSON.stringify(now)}）`);
      else if (PLACE_TEXT[key] !== now)
        fail(`${where}: 在処 ${key} の行が覚えた字面と違う（覚えた ${JSON.stringify(PLACE_TEXT[key])}、いま ${JSON.stringify(now)}）`);
    }
  }
};
const walkText = (x: unknown, where: string): void => {
  if (typeof x === "string") placeTextCheck(where, x);
  else if (Array.isArray(x)) x.forEach((v, i) => walkText(v, `${where}[${i}]`));
  else if (x && typeof x === "object") {
    const o = x as Json;
    const w = typeof o.id === "string" ? `${where} ${o.id}` : where;
    for (const [k, v] of Object.entries(o)) walkText(v, `${w}.${k}`);
  }
};
for (const f of ["rows.json", "screens.json", "settings.json", "external.json", "dmodel.json"]) {
  walkText(read(join(dirname(values.lists!), f)), f);
}
walkText(TJ, "steps.json");
walkText(CFG, "config.json");
for (const key of Object.keys(PLACE_TEXT)) if (!textChecked.has(key)) fail(`place_text.json の ${key} はどの在処も指さない`);

if (errors.length) {
  for (const e of errors) process.stderr.write(`赤: ${e}\n`);
  process.stderr.write(`${errors.length} 件\n`);
  process.exit(1);
}
process.stdout.write(
  `緑: 経路 ${listed.length}・操作 ${ops.size}・画面 ${screens.size}・設定 ${settings.size}・外部 ${systems.size}・外部の物×処理 ${xops.size}・表 ${tables.size}・手順 ${goals.size}・要件詳細 ${RD.length}\n`,
);
process.stdout.write(`緑: 非機能要件 ${NF.length}\n`);
process.stdout.write(`緑: 要件詳細を付けない行 ${ND.length}\n`);
process.stdout.write(`緑: 実装の在処 ${places}\n`);
process.stdout.write(`緑: 在処の字面 ${textChecked.size}\n`);
