// 7 覧のデータを確かめる。食い違いが 1 つでもあれば 1 で終わる。
// node site/requirements/check.ts [--lists data/lists.json] [--steps data/steps.json] [--config data/config.json] [--routes docs/routes.md]
//   [--details data/details.json] [--premises formal/premises.json] [--nonfunctional data/nonfunctional.json] [--no-detail data/no_detail.json]
//   [--place-text data/place_text.json] [--fix [--base <commit>]]
// --fix: src の行を動かした後に、在処を git diff の行の写像で今の行へ動かしてから確かめる（9 の上の注釈）
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

type Json = Record<string, any>;

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = join(HERE, "../..");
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
    fix: { type: "boolean", default: false },
    base: { type: "string" },
  },
});
const read = (f: string): any => JSON.parse(readFileSync(f, "utf8"));

// 在処（8・9 と --fix）
const PLACE_REF =
  /(?<![\w./{}-])((?:[\w.-]+\/)*(?:[\w-]+\.(?:rs|toml|ya?ml|json|ts|mjs|sh|md|html|py)|Dockerfile))(?![\w.-])(?::(\d+(?:-\d+)?(?:, ?\d+(?:-\d+)?)*))?/g;
const PLACE_FILES = ["rows.json", "screens.json", "settings.json", "external.json", "dmodel.json"];
const TEXT_MAX = 120;
// 行の印。行と次の行の字面に、.rs では直前の impl の行と fn の名を足す。同じ字面の行が file に幾つもあっても、
// 印で見分ける（R2: main.rs の頭に 4 行足すと、100 行目は別の塊の同じ cfg の行に当たっていた）
type Mark = { line: string; next: string; fn?: string };
const FN_LINE = /^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+(\w+)/;
const IMPL_LINE = /^\s*impl\b/;
const clip = (s: string | undefined): string => (s ?? "").trim().slice(0, TEXT_MAX);
const marksOf = (path: string, src: string[]): Mark[] => {
  let impl = "";
  let fn = "";
  return src.map((l, i) => {
    const m: Mark = { line: clip(l), next: clip(src[i + 1]) };
    if (path.endsWith(".rs")) {
      if (IMPL_LINE.test(l)) impl = clip(l);
      fn = l.match(FN_LINE)?.[1] ?? fn;
      m.fn = `${impl} ${fn}`.trim();
    }
    return m;
  });
};
// .rs でない file（Cargo.toml・Dockerfile・rust-toolchain.toml など）は、版上げで赤にしないよう数字の並びを伏せて比べる
const masked = (path: string, s: string): string => (path.endsWith(".rs") ? s : s.replace(/\d+(?:\.\d+)*/g, "0"));
const sameMark = (path: string, a: Mark | undefined, b: Mark | undefined): boolean =>
  !!a && !!b && masked(path, a.line) === masked(path, b.line) && masked(path, a.next) === masked(path, b.next) && a.fn === b.fn;
const splitLines = (text: string): string[] => text.replace(/\n$/, "").split("\n");
const keyOf = (path: string, from: number): string => `${path}:${from}`;
const sortKeys = (o: Record<string, Mark>): Record<string, Mark> =>
  Object.fromEntries(
    Object.entries(o).sort(([a], [b]) => {
      const [pa, la] = a.split(":");
      const [pb, lb] = b.split(":");
      return pa! < pb! ? -1 : pa! > pb! ? 1 : Number(la) - Number(lb);
    }),
  );
const writeJson = (f: string, x: unknown): void => writeFileSync(f, `${JSON.stringify(x, null, 1)}\n`);

// --fix。在処は、base（既定は origin/main との merge-base）の src で place_text.json の印と合う鍵だけを、
// git diff -U0 の行の写像で動かし（範囲の終わりも写す）、印を付け直す。変えた塊の中の行（始まりか終わり）に掛かる鍵と、
// 始まりと次の行の間に行が足された鍵は動かさず、一覧に出して 1 で終わる。
// 字面での探し直しはしない（試作で src/web/admin.rs:999 を 1010 でなく 991 に動かした）
let fixStuck = 0;
if (values.fix) {
  // diff の並べ方を固定する。設定（diff.indentHeuristic=false など）しだいで、足した塊の 1 行目が元の行と組まれ、
  // 印を足した行のほうへ付け直してしまう（#229 の 3 巡目の査読 T1）
  const git = (...args: string[]): string =>
    execFileSync("git", ["-c", "diff.indentHeuristic=true", "-c", "diff.algorithm=myers", ...args], { cwd: ROOT, encoding: "utf8", maxBuffer: 1 << 26 });
  const base = values.base ?? git("merge-base", "HEAD", "origin/main").trim();
  const PT: Record<string, Mark> = read(values["place-text"]!);
  type Hunk = { from: number; to: number; shift: number; newFrom: number; newCount: number };
  const mappers = new Map<string, ((n: number) => number | undefined) | null>();
  const baseMarks = new Map<string, Mark[]>();
  const hunksOf = new Map<string, Hunk[]>();
  const mapperOf = (path: string): ((n: number) => number | undefined) | null => {
    if (!mappers.has(path)) {
      let baseSrc: string;
      try {
        baseSrc = git("show", `${base}:${path}`);
      } catch {
        mappers.set(path, null);
        return null;
      }
      const hunks = [...git("diff", "--no-ext-diff", "--no-color", "-U0", base, "--", path).matchAll(/^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/gm)].map(
        (m): Hunk => {
          const a = Number(m[1]);
          const b = m[2] === undefined ? 1 : Number(m[2]);
          const c = Number(m[3]);
          const d = m[4] === undefined ? 1 : Number(m[4]);
          // b = 0 は a 行の後ろへの挿入
          return b === 0 ? { from: a + 1, to: a + 1, shift: d, newFrom: c, newCount: d } : { from: a, to: a + b, shift: d - b, newFrom: c, newCount: d };
        },
      );
      hunksOf.set(path, hunks);
      const marks = marksOf(path, splitLines(baseSrc));
      baseMarks.set(path, marks);
      const map = (n: number): number | undefined => {
        let shift = 0;
        for (const h of hunks) {
          if (n >= h.from && n < h.to) return undefined;
          if (n >= h.to) shift += h.shift;
        }
        return n + shift;
      };
      mappers.set(path, (n) => (n >= 1 && n <= marks.length ? map(n) : undefined));
    }
    return mappers.get(path)!;
  };
  // 鍵ごとに、base の印と合い、始まりとその鍵で始まる全部の範囲の終わりが写せるときだけ動かす
  const targets = [...PLACE_FILES.map((f) => join(dirname(values.lists!), f)), values.steps!, values.config!, join(HERE, "index.html")];
  const texts = new Map(targets.map((f) => [f, readFileSync(f, "utf8")]));
  const spansOf = (text: string): Array<[string, number, number | undefined]> =>
    [...text.matchAll(PLACE_REF)].flatMap(([, path, lines]) =>
      (lines ? lines.split(/, ?/) : []).map((span) => {
        const [from, to] = span.split("-").map(Number);
        return [path!, from!, to] as [string, number, number | undefined];
      }),
    );
  // base の印と合う鍵は、始まりが動かなくても範囲の終わりを写し、印をいまの file から付け直す（始まりの行は diff が
  // 変えていないので、変わり得るのは次の行と fn の名だけ）。始まりか、その鍵で始まるどれかの範囲の終わりが変えた塊に
  // 掛かれば、その鍵は何も書き換えない
  const dest = new Map<string, number>();
  const stuck = new Set<string>();
  const nowLines = new Map<string, string[]>();
  const nowLinesOf = (path: string): string[] => {
    if (!nowLines.has(path)) nowLines.set(path, splitLines(readFileSync(join(ROOT, path), "utf8")));
    return nowLines.get(path)!;
  };
  const nowMarks = new Map<string, Mark[]>();
  const nowMarksOf = (path: string): Mark[] => {
    if (!nowMarks.has(path)) nowMarks.set(path, marksOf(path, nowLinesOf(path)));
    return nowMarks.get(path)!;
  };
  // 印の次の行を付け直してよいのは、base の次の行が to + 1 に写るか、変えた塊の中にあってその塊の新しい側が
  // to + 1 から始まるときか、始まりと次の行の間に足した行のどれもが始まりの行と別の字面のとき。足した行のどれかが
  // 始まりと同じ字面なら、diff が足した塊の 1 行目を元の始まりと組んだ疑いがあるので書き換えない（#229 の T1:
  // .route( の前に .route( の塊を足す形）。fn の行の後ろに引数の行を足す形は通す
  const nextFollows = (path: string, from: number, to: number): boolean => {
    const now = nowLinesOf(path);
    if (from + 1 > baseMarks.get(path)!.length) return to === now.length;
    const n = mapperOf(path)!(from + 1);
    if (n !== undefined) {
      const start = masked(path, clip(now[to - 1]));
      return now.slice(to, n - 1).every((l) => masked(path, clip(l)) !== start);
    }
    const h = hunksOf.get(path)!.find((x) => from + 1 >= x.from && from + 1 < x.to)!;
    return h.newCount > 0 && h.newFrom === to + 1;
  };
  const pathOf = (key: string): string => key.slice(0, key.lastIndexOf(":"));
  for (const key of Object.keys(PT)) {
    const path = pathOf(key);
    const from = Number(key.slice(key.lastIndexOf(":") + 1));
    const map = mapperOf(path);
    if (!map || !sameMark(path, PT[key], baseMarks.get(path)![from - 1])) continue;
    const to = map(from);
    if (to !== undefined) {
      if (nextFollows(path, from, to)) dest.set(key, to);
      else stuck.add(key);
      continue;
    }
    // 始まりが変えた塊に掛かっても、塊の新しい側の同じ位置の印が覚えた印と合う（.rs でない file は数字を伏せて）なら
    // 動かさずに印を付け直す（Cargo.toml:38 の版の行そのものを上げる形）
    const h = hunksOf.get(path)!.find((x) => from >= x.from && from < x.to)!;
    const pos = h.newFrom + (from - h.from);
    if (from - h.from < h.newCount && sameMark(path, PT[key], nowMarksOf(path)[pos - 1])) dest.set(key, pos);
    else stuck.add(key);
  }
  for (const text of texts.values())
    for (const [path, from, to] of spansOf(text)) {
      const key = keyOf(path, from);
      if (dest.has(key) && to !== undefined && mapperOf(path)!(to) === undefined) {
        dest.delete(key);
        stuck.add(key);
      }
    }
  // 動かした先が、書き換えない鍵と別の印で重なるなら動かさない
  for (const [key, to] of [...dest]) {
    const d = keyOf(pathOf(key), to);
    if (d !== key && d in PT && !dest.has(d) && !sameMark(pathOf(key), PT[d], PT[key])) {
      dest.delete(key);
      stuck.add(key);
    }
  }
  let moved = 0;
  const restamped: string[] = [];
  for (const [f, text] of texts) {
    const out = text.replace(PLACE_REF, (ref: string, path: string, lines: string | undefined) => {
      if (!lines) return ref;
      const nl = lines.replace(/(\d+)(?:-(\d+))?/g, (span: string, a: string, b: string | undefined) => {
        const to = dest.get(keyOf(path, Number(a)));
        if (to === undefined) return span;
        return b === undefined ? `${to}` : `${to}-${mapperOf(path)!(Number(b))}`;
      });
      return ref.slice(0, ref.length - lines.length) + nl;
    });
    if (out !== text) writeFileSync(f, out);
  }
  const next: Record<string, Mark> = {};
  for (const [key, mark] of Object.entries(PT)) {
    const to = dest.get(key);
    if (to === undefined) {
      next[key] ??= mark;
      continue;
    }
    if (to !== Number(key.slice(key.lastIndexOf(":") + 1))) moved++;
    const path = pathOf(key);
    const now = nowMarksOf(path)[to - 1]!;
    if (JSON.stringify(now) !== JSON.stringify(mark))
      restamped.push(`${key} → ${keyOf(path, to)}: 前 ${JSON.stringify(mark)}\n      いま ${JSON.stringify(now)}`);
    next[keyOf(path, to)] = now;
  }
  writeJson(values["place-text"]!, sortKeys(next));
  execFileSync(process.execPath, [join(HERE, "assemble.ts")], { stdio: ["ignore", "ignore", "inherit"] });
  process.stdout.write(`--fix: base ${base.slice(0, 12)} から在処の鍵 ${moved} 件を動かした（印が変わって付け直した鍵 ${restamped.length} 件）。変えた塊に掛かって動かさなかった鍵 ${stuck.size} 件\n`);
  // 付け直した印は、在処の文と今の行が合うかを人が見比べられるように、前と今を並べる
  for (const r of restamped) process.stdout.write(`  付け直した: ${r}\n`);
  for (const key of [...stuck].sort()) process.stdout.write(`  動かさなかった: ${key}\n`);
  fixStuck = stuck.size;
}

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
for (const f of PLACE_FILES) {
  walkPlaces(read(join(dirname(values.lists!), f)), f);
}
if (places === 0) fail("7 覧の元の file から在処が 1 つも読めない");

// 9. 在処の範囲の始まりと終わりの行の印。8 は file と行数しか見ないので、code に行が足されて在処が別の関数を指しても緑のまま。
// 7 覧の元の file・steps・config の全部の欄（文の欄も）に書いた「道:行」の範囲ごとに、始まりと終わりの行の印（行と次の行の、前後の空白を
// 除いた先頭 TEXT_MAX 字。.rs では直前の impl の行と fn の名も）を data/place_text.json に「道:行」の鍵で持ち、いまの file の
// その行と比べる。印が file の中で 2 行以上に当たる鍵も赤にする（ずれて同じ印の別の行に当たると、比べても気づけない）。
// src の行を動かしたら --fix で動かす。印だけ写し直すと、ずれた在処を緑にしてしまう。
const PLACE_TEXT: Record<string, Mark> = read(values["place-text"]!);
const markCache = new Map<string, Mark[]>();
const marksNow = (path: string, src: string[]): Mark[] => {
  if (!markCache.has(path)) markCache.set(path, marksOf(path, src));
  return markCache.get(path)!;
};
const textChecked = new Set<string>();
const placeTextCheck = (where: string, text: string): void => {
  for (const [ref, path, lines] of text.matchAll(PLACE_REF)) {
    if (!lines) continue;
    const src = textOf(path!);
    if (!src) {
      fail(`${where}: 在処 ${ref} の file が無い`);
      continue;
    }
    const marks = marksNow(path!, src);
    for (const span of lines.split(/, ?/)) {
      const [from, to] = span.split("-").map(Number) as [number, number | undefined];
      const key = keyOf(path!, from);
      textChecked.add(key);
      const now = marks[from - 1];
      if (now === undefined) fail(`${where}: 在処 ${key} の行が file（${src.length} 行）に無い`);
      else if (!(key in PLACE_TEXT)) fail(`${where}: 在処 ${key} の印が place_text.json に無い（いまの印 ${JSON.stringify(now)}）`);
      else if (!sameMark(path!, PLACE_TEXT[key], now))
        fail(`${where}: 在処 ${key} の行が覚えた印と違う（覚えた ${JSON.stringify(PLACE_TEXT[key])}、いま ${JSON.stringify(now)}）`);
      else if (marks.filter((m) => sameMark(path!, m, now)).length > 1)
        fail(`${where}: 在処 ${key} の印が file の中で 2 行以上に当たる（範囲の始まりを、印の重ならない行へ動かす）`);
      // 範囲の終わりの行も印と比べる。範囲の中に行を足すと、始まりは動かず終わりだけが別の行に当たる（A-018 の
      // src/registration.rs の範囲は、終わりが次の fn の頭に掛かっていた）。終わりの行は `}` のように file の中で重なりやすいので、重なりは見ない。そのため、終わりの印が file の中で 2 行以上に当たる範囲では（12-12 の数えで終わりの鍵 251 のうち 49）、範囲の中に行を足しても、ずれた終わりが同じ字面の別の行に当たって、その範囲は赤にならないことがある
      if (to === undefined || to === from) continue;
      const endKey = keyOf(path!, to);
      textChecked.add(endKey);
      const end = marks[to - 1];
      if (end === undefined) {
        fail(`${where}: 在処 ${ref} の終わり ${endKey} の行が file（${src.length} 行）に無い`);
        continue;
      }
      if (!(endKey in PLACE_TEXT)) fail(`${where}: 在処 ${ref} の終わり ${endKey} の印が place_text.json に無い（いまの印 ${JSON.stringify(end)}）`);
      else if (!sameMark(path!, PLACE_TEXT[endKey], end))
        fail(`${where}: 在処 ${ref} の終わり ${endKey} の行が覚えた印と違う（覚えた ${JSON.stringify(PLACE_TEXT[endKey])}、いま ${JSON.stringify(end)}）`);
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
const errorsBefore9 = errors.length;
for (const f of PLACE_FILES) {
  walkText(read(join(dirname(values.lists!), f)), f);
}
walkText(TJ, "steps.json");
walkText(CFG, "config.json");
const markErrors = errors.length - errorsBefore9;
for (const key of Object.keys(PLACE_TEXT)) if (!textChecked.has(key)) fail(`place_text.json の ${key} はどの在処も指さない`);

if (errors.length) {
  for (const e of errors) process.stderr.write(`赤: ${e}\n`);
  process.stderr.write(`${errors.length} 件\n`);
  if (markErrors)
    process.stderr.write(
      "在処の印の赤があります。src の行を動かしたなら、node site/requirements/check.ts --fix を走らせて在処を動かし、残った赤を手で直してください（site/requirements/README.md）\n",
    );
  process.exit(1);
}
process.stdout.write(
  `緑: 経路 ${listed.length}・操作 ${ops.size}・画面 ${screens.size}・設定 ${settings.size}・外部 ${systems.size}・外部の物×処理 ${xops.size}・表 ${tables.size}・手順 ${goals.size}・要件詳細 ${RD.length}\n`,
);
process.stdout.write(`緑: 非機能要件 ${NF.length}\n`);
process.stdout.write(`緑: 要件詳細を付けない行 ${ND.length}\n`);
process.stdout.write(`緑: 実装の在処 ${places}\n`);
process.stdout.write(`緑: 在処の印 ${textChecked.size}\n`);
// 終わりだけが変えた塊に掛かる在処は、塊が終わりの行の印を変えなければ照合では緑のまま残るので、--fix の側で止める
if (fixStuck) {
  process.stderr.write(`--fix が動かさなかった鍵が ${fixStuck} 件あります。code を読んで在処と place_text.json の印を手で直してください\n`);
  process.exit(1);
}
