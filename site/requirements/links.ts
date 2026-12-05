// 要件の結びを導いて、覆いの穴を数える。結びは保存しない: 7 覧の行→要件詳細は要件詳細の from から、
// 7 覧の行→非機能要件は非機能要件の links から、毎回作る。行が結ぶ操作に要件詳細があれば、その行は操作を通して覆うとする。
// node site/requirements/links.ts [--json] [--lists data/lists.json] [--steps data/steps.json]
//   [--details data/details.json] [--nonfunctional data/nonfunctional.json] [--routes docs/routes.md]
// 数えるだけで、穴があっても 0 で終わる（赤にするかは件数を見てから決める）。データが読めないときは 1。
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

type Json = Record<string, any>;

const HERE = dirname(fileURLToPath(import.meta.url));
const { values } = parseArgs({
  options: {
    json: { type: "boolean", default: false },
    lists: { type: "string", default: join(HERE, "data/lists.json") },
    steps: { type: "string", default: join(HERE, "data/steps.json") },
    details: { type: "string", default: join(HERE, "data/details.json") },
    nonfunctional: { type: "string", default: join(HERE, "data/nonfunctional.json") },
    routes: { type: "string", default: join(HERE, "../../docs/routes.md") },
  },
});
const read = (f: string): any => JSON.parse(readFileSync(f, "utf8"));
const L: Json = read(values.lists!);
const TJ: Json[] = read(values.steps!);
const RD: Json[] = read(values.details!).RD;
const NF: Json[] = read(values.nonfunctional!).NF;

// 要件詳細が指す 7 覧の行（前提 P- は 7 覧の外なので数えない）
// データモデルの行は表の名で数える。from・links はその id（D-xxx）でも指せるので、表の名に読み替える
const tableOfDid = new Map<string, string>(L.DMR.map((t: Json) => [t.did, t.id]));
const rowKey = (id: string): string => tableOfDid.get(id) ?? id;
const detailsOf = new Map<string, string[]>();
for (const d of RD) {
  for (const f of d.from as string[]) {
    if (f.startsWith("P-")) continue;
    detailsOf.set(rowKey(f), [...(detailsOf.get(rowKey(f)) ?? []), d.id]);
  }
}

// 非機能要件が links で指す 7 覧の行（確かめ方の有る非機能要件だけ）
const nfOf = new Map<string, string[]>();
for (const n of NF) {
  if (!(n.verify ?? []).length) continue;
  for (const l of n.links ?? []) nfOf.set(rowKey(l), [...(nfOf.get(rowKey(l)) ?? []), n.id]);
}

// 7 覧の一覧ごとの行と、その行が結ぶ操作（物×処理×権限の行）。操作に要件詳細があれば「操作を通して覆う」とする
const opOf = (id: string): string => id.split("#")[0]!;
const gateOps = (st: string): string[] =>
  Object.entries(L.GATE as Record<string, string[]>)
    .filter(([, sts]) => sts.includes(st))
    .map(([op]) => opOf(op));
const xsOps = (x: string): string[] =>
  Object.entries(L.OPEXT as Record<string, string[]>)
    .filter(([, xs]) => xs.includes(x))
    .map(([op]) => op);
type Item = { id: string; ops: string[] };
const lists: [string, Item[]][] = [
  ["物×処理×権限", L.ROWS.map((r: Json) => ({ id: r.id, ops: [] }))],
  ["画面", L.SCREENS.map((s: Json) => ({ id: s.id, ops: s.ops ?? [] }))],
  [
    "設定項目",
    L.ST.map((s: Json) => ({ id: s.id, ops: [...(L.GPID[s.id] ?? []).map(opOf), ...gateOps(s.id)] })),
  ],
  ["外部システム", L.XS.map((x: Json) => ({ id: x.id, ops: [...(x.parents ?? []), ...xsOps(x.id)] }))],
  ["外部の物×処理", L.XOR.map((x: Json) => ({ id: x.id, ops: x.a_ops ?? [] }))],
  ["データモデル", L.DMR.map((t: Json) => ({ id: t.id, ops: L.DMOP[t.id]?.o ?? [] }))],
  ["手順", TJ.flatMap((t: Json) => (t.steps ?? []).map((s: Json) => ({ id: s.id, ops: s.ops ?? [] })))],
];
const emptyLists = lists.filter(([, items]) => !items.length).map(([name]) => name);
if (emptyLists.length) {
  console.error(`7 覧の一覧が空: ${emptyLists.join("・")}`);
  process.exit(1);
}
const rowIds = new Set(lists.flatMap(([, items]) => items.map((i) => i.id)));
const unknownFrom = [...detailsOf.keys()].filter((id) => !rowIds.has(id));
if (unknownFrom.length) {
  console.error(`要件詳細の from に、どの一覧にも無い行がある: ${unknownFrom.join("・")}`);
  process.exit(1);
}

// 経路→7 覧の行（子の行の route）
const routeKey = (place: string, method: string, path: string): string => `${place} ${method} ${path}`;
const routes = readFileSync(values.routes!, "utf8")
  .split("\n")
  .map((line) => line.match(/^\| (base|top|fido) \| ([A-Z]+) \| `([^`]+)` \|/))
  .filter((m): m is RegExpMatchArray => m !== null)
  .map((m) => routeKey(m[1]!, m[2]!, m[3]!));
if (!routes.length) {
  console.error("docs/routes.md から経路が 1 つも読めない");
  process.exit(1);
}
const rowsOfRoute = new Map<string, string[]>();
for (const r of L.ROWS as Json[]) {
  for (const c of r.children) {
    if (!c.route) continue;
    const k = routeKey(c.route.place, c.route.method, c.route.path);
    rowsOfRoute.set(k, [...(rowsOfRoute.get(k) ?? []), r.id]);
  }
}

const holes = {
  rowsWithoutDetail: lists.map(([name, items]) => ({
    name,
    total: items.length,
    direct: items.filter((i) => detailsOf.has(i.id)).length,
    viaOps: items.filter((i) => !detailsOf.has(i.id) && i.ops.some((op) => detailsOf.has(op))).length,
    viaNf: items.filter((i) => !detailsOf.has(i.id) && !i.ops.some((op) => detailsOf.has(op)) && nfOf.has(i.id))
      .length,
    without: items
      .filter((i) => !detailsOf.has(i.id) && !i.ops.some((op) => detailsOf.has(op)) && !nfOf.has(i.id))
      .map((i) => i.id),
  })),
  routesWithoutRow: routes.filter((k) => !rowsOfRoute.has(k)),
  routesWithoutDetail: routes
    .filter((k) => rowsOfRoute.has(k) && !rowsOfRoute.get(k)!.some((id) => detailsOf.has(id)))
    .map((k) => ({ route: k, rows: rowsOfRoute.get(k)! })),
  nfWithoutVerify: NF.filter((n) => !(n.verify ?? []).length).map((n) => n.id),
  nfManualOnly: NF.filter((n) => (n.verify ?? []).length && n.verify.every((v: Json) => v.how === "manual")).map(
    (n) => n.id,
  ),
};

if (values.json) {
  console.log(JSON.stringify({ details: RD.length, routes: routes.length, nf: NF.length, holes }, null, 2));
  process.exit(0);
}

const out: string[] = [
  "# 要件の結びの穴",
  "",
  `要件詳細 ${RD.length} 件の from から導いた。経路 ${routes.length}・非機能要件 ${NF.length}。`,
  "",
  "| 7 覧 | 行 | 要件詳細が直接指す | 結ぶ操作を通して | 非機能要件を通して | 無し（穴） |",
  "|---|---|---|---|---|---|",
  ...holes.rowsWithoutDetail.map(
    (l) => `| ${l.name} | ${l.total} | ${l.direct} | ${l.viaOps} | ${l.viaNf} | ${l.without.length} |`,
  ),
  "",
  "| 穴 | 件数 |",
  "|---|---|",
  `| 7 覧に行の無い経路 | ${holes.routesWithoutRow.length} / ${routes.length} |`,
  `| 行はあるが、その行に要件詳細の無い経路 | ${holes.routesWithoutDetail.length} / ${routes.length} |`,
  `| 確かめ方の無い非機能要件 | ${holes.nfWithoutVerify.length} / ${NF.length} |`,
  `| 確かめ方が手だけの非機能要件 | ${holes.nfManualOnly.length} / ${NF.length} |`,
  "",
];
for (const l of holes.rowsWithoutDetail) {
  if (l.without.length) out.push(`- 要件詳細の無い行（${l.name}）: ${l.without.join("・")}`);
}
if (holes.routesWithoutRow.length) out.push(`- 行の無い経路: ${holes.routesWithoutRow.map((k) => `\`${k}\``).join("・")}`);
if (holes.routesWithoutDetail.length) {
  out.push(
    `- 要件詳細の無い経路: ${holes.routesWithoutDetail.map((r) => `\`${r.route}\`（${r.rows.join("・")}）`).join("・")}`,
  );
}
if (holes.nfWithoutVerify.length) out.push(`- 確かめ方の無い非機能要件: ${holes.nfWithoutVerify.join("・")}`);
if (holes.nfManualOnly.length) out.push(`- 確かめ方が手だけの非機能要件: ${holes.nfManualOnly.join("・")}`);
console.log(out.join("\n"));
