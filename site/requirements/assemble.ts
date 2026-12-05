// data/*.json の 7 覧を 1 つの data/lists.json にまとめる。手順（steps.json）と設定（config.json）は build に別に渡す。
// node site/requirements/assemble.ts
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const DATA = join(dirname(fileURLToPath(import.meta.url)), "data");

// 覧の file → lists.json に入れる鍵。notes・outside など頁が読まない鍵は入れない
const PARTS: Record<string, string[]> = {
  "rows.json": ["ROWS"],
  "screens.json": ["SCREENS", "CHECK"],
  "settings.json": ["ST", "SCL", "GN", "GATE", "OV", "SP", "UR"],
  "external.json": ["XS", "XOR", "XO"],
  "dmodel.json": ["DMR", "OPDM", "DMOP"],
};

const lists: Record<string, unknown> = {};
for (const [file, keys] of Object.entries(PARTS)) {
  const part = JSON.parse(readFileSync(join(DATA, file), "utf8")) as Record<string, unknown>;
  for (const key of keys) {
    if (!(key in part)) throw new Error(`${file} has no ${key}`);
    lists[key] = part[key];
  }
}
// 両向きの結びは片方だけを元の file に置き、もう片方はここで導く（README の「結びは 1 か所に置く」）
type Rec = Record<string, any>;
const derived = (where: string, has: boolean): void => {
  if (has) throw new Error(`${where} は導く向きなので元の file に書かない`);
};
const byKey = (pairs: Array<[string, string]>): Record<string, string[]> => {
  const out: Record<string, string[]> = {};
  for (const [k, v] of [...pairs].sort(([a], [b]) => a.localeCompare(b))) if (!(out[k] ??= []).includes(v)) out[k].push(v);
  for (const v of Object.values(out)) v.sort();
  return out;
};
// 設定 → 絞る子の行（GPID）は、子の行 → 効く設定（GATE）の逆
const gate = lists.GATE as Record<string, string[]>;
derived("settings.json の GPID", "GPID" in JSON.parse(readFileSync(join(DATA, "settings.json"), "utf8")));
lists.GPID = byKey(Object.entries(gate).flatMap(([pid, sts]) => sts.map((st) => [st, pid] as [string, string])));
// 操作 → 外部システム（OPEXT）と外部システム → 操作（XS.parents）は、外部の物×処理 → 操作（XOR.a_ops）を外部システムへ寄せたもの
const opSys: Array<[string, string]> = (lists.XOR as Rec[]).flatMap((x) => (x.a_ops as string[]).map((o) => [o, x.system] as [string, string]));
const sysOps = byKey(opSys.map(([o, x]) => [x, o]));
const ext = JSON.parse(readFileSync(join(DATA, "external.json"), "utf8")) as Rec;
derived("external.json の OPEXT", "OPEXT" in ext);
lists.XS = (lists.XS as Rec[]).map((x) => {
  derived(`external.json の XS ${x.id}.parents`, "parents" in x);
  const { fail, exits, outside, note, ...head } = x;
  return { ...head, parents: sysOps[x.id] ?? [], fail, exits, outside, note };
});
// 表 → 使う操作（DMOP.o・m）は、操作 → 記録する表（OPDM）の逆。横断の表は OPDM が名指さないので、DMOP に書いたものを使う
const useOf: Record<string, { o: string[]; m: string[] }> = {};
for (const [o, list] of Object.entries(lists.OPDM as Record<string, Array<[string, string, number]>>))
  for (const [, name, sure] of list) {
    // 確かさは 1（確か）か 0（見込み）。ほかの値だと黙って o か m に振り分けてしまう
    if (sure !== 0 && sure !== 1) throw new Error(`dmodel.json の OPDM ${o} ${name}: 確かさは 1 か 0（${JSON.stringify(sure)}）`);
    const use = (useOf[name] ??= { o: [], m: [] });
    if (use.o.includes(o) || use.m.includes(o)) throw new Error(`dmodel.json の OPDM ${o}: ${name} を 2 度書いている`);
    use[sure ? "o" : "m"].push(o);
  }
lists.DMOP = Object.fromEntries(
  Object.entries(lists.DMOP as Record<string, Rec>).map(([name, u]) => {
    if (u.x) {
      if (!Array.isArray(u.o) || !Array.isArray(u.m)) throw new Error(`dmodel.json の DMOP ${name}: 横断の表は o と m を書く`);
      return [name, u];
    }
    derived(`dmodel.json の DMOP ${name}.o・m`, "o" in u || "m" in u);
    const use = useOf[name] ?? { o: [], m: [] };
    return [name, { o: use.o.sort(), m: use.m.sort(), ...u }];
  }),
);
const order = ["ROWS", "SCREENS", "CHECK", "ST", "SCL", "GN", "GPID", "GATE", "OV", "SP", "UR", "XS", "XOR", "OPEXT", "XO", "DMR", "OPDM", "DMOP"];
lists.OPEXT = byKey(opSys);
// どの外部にも結ばない操作（XO.unlinked_parents）も、OPEXT に無い操作として導く
const xo = lists.XO as Rec;
derived("external.json の XO.unlinked_parents", "unlinked_parents" in xo);
const linked = lists.OPEXT as Record<string, string[]>;
lists.XO = { ...xo, unlinked_parents: (lists.ROWS as Rec[]).map((r) => r.id as string).filter((id) => !(id in linked)) };
const ordered = Object.fromEntries(order.map((k) => [k, lists[k]]));

writeFileSync(join(DATA, "lists.json"), `${JSON.stringify(ordered, null, 1)}\n`);
process.stdout.write(`${Object.keys(ordered).join(" ")}\n`);
