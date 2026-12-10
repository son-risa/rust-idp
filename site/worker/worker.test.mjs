// node site/worker/worker.test.mjs で回す。fetch を差し替え、上流へは出ない。
import assert from "node:assert/strict";
import worker from "./worker.mjs";

const calls = [];
globalThis.fetch = async (url) => {
  calls.push(url);
  if (url.endsWith("/rust-idp/ja")) {
    return new Response(null, { status: 301, headers: { location: "https://son-risa.github.io/rust-idp/ja/" } });
  }
  if (url.endsWith("/maynae/ja")) {
    return new Response(null, { status: 301, headers: { location: "https://son-risa.github.io/maynae/ja/" } });
  }
  if (url.endsWith("/docs-amate-ai/ja")) {
    return new Response(null, { status: 301, headers: { location: "https://son-risa.github.io/docs-amate-ai/ja/" } });
  }
  if (url.includes("/docs-amate-ai/") && url.includes("nope")) {
    return new Response("not found", { status: 404, headers: { "content-type": "text/html" } });
  }
  if (url.endsWith("/amate-apple/ja")) {
    return new Response(null, { status: 301, headers: { location: "https://son-risa.github.io/amate-apple/ja/" } });
  }
  return new Response("x", { status: 200, headers: { "content-type": "text/html" } });
};
const get = (path, method = "GET") => worker.fetch(new Request("https://docs.amate.ai" + path, { method }));

// SITES に当たらない道はトップの Pages へ。/ は 301 しない。
let r = await get("/");
assert.equal(r.status, 200);
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/");
r = await get("/?a=1");
assert.equal(r.status, 200);
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/?a=1");
assert.equal(r.headers.get("x-content-type-options"), "nosniff");
r = await get("/idpx/");
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/idpx/");
r = await get("/nope");
assert.equal(r.status, 404);
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/nope");
r = await get("/ja");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/ja/");
r = await get("/", "HEAD");
assert.equal(r.status, 200);

r = await get("/idp?a=1");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/idp/?a=1");

r = await get("/idp/?a=1");
assert.equal(r.status, 200);
assert.equal(calls.at(-1), "https://son-risa.github.io/rust-idp/?a=1");
assert.equal(r.headers.get("x-content-type-options"), "nosniff");

r = await get("/idp/ja");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/idp/ja/");

r = await get("/apple");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/apple/");

r = await get("/apple/en/privacy/?x=1");
assert.equal(r.status, 200);
assert.equal(calls.at(-1), "https://son-risa.github.io/amate-apple/en/privacy/?x=1");

r = await get("/apple/ja");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/apple/ja/");

r = await get("/maynae");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/maynae/");

r = await get("/maynae/ja/?x=1");
assert.equal(r.status, 200);
assert.equal(calls.at(-1), "https://son-risa.github.io/maynae/ja/?x=1");

r = await get("/maynae/ja");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/maynae/ja/");

// 頭が似ているだけの道は、製品の Pages でなくトップの Pages へ。
r = await get("/maynaex/");
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/maynaex/");
r = await get("/applex/");
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/applex/");
r = await get("/amate-apple/");
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/amate-apple/");

r = await get("/idp/", "POST");
assert.equal(r.status, 405);

console.log("ok");
