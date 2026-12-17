// node site/worker/worker.test.mjs で回す。fetch を差し替え、上流へは出ない。
import assert from "node:assert/strict";
import worker from "./worker.mjs";

const calls = [];
const methods = [];
globalThis.fetch = async (url, init) => {
  calls.push(url);
  methods.push(init?.method);
  if (url.endsWith("/docs-amate-ai/bare")) {
    return new Response(null, { status: 301, headers: { location: "https://son-risa.github.io/docs-amate-ai" } });
  }
  if (url.endsWith("/rust-idp/bare")) {
    return new Response(null, { status: 301, headers: { location: "https://son-risa.github.io/rust-idp" } });
  }
  if (url.endsWith("/rust-idp/ja")) {
    return new Response(null, { status: 301, headers: { location: "https://son-risa.github.io/rust-idp/ja/" } });
  }
  if (url.endsWith("/amate/ja")) {
    return new Response(null, { status: 301, headers: { location: "https://son-risa.github.io/amate/ja/" } });
  }
  if (url.endsWith("/req-tools/ja")) {
    return new Response(null, { status: 301, headers: { location: "https://son-risa.github.io/req-tools/ja/" } });
  }
  if (url.endsWith("/vicara/ja")) {
    return new Response(null, { status: 301, headers: { location: "https://son-risa.github.io/vicara/ja/" } });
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
assert.equal(methods.at(-1), "HEAD");
// 上流が repo の根へ / 無しで転送しても、docs.amate.ai の道は / で終わる。
r = await get("/bare");
assert.equal(r.headers.get("location"), "https://docs.amate.ai/");
r = await get("/idp/bare");
assert.equal(r.headers.get("location"), "https://docs.amate.ai/idp/");
// 符号化した / と \ は上流へ渡さない。
const sent = calls.length;
for (const p of ["/..%2frust-idp/", "/x/..%2F..%2frust-idp/", "/idp/..%2fx", "/%5cevil.com/"]) {
  r = await get(p);
  assert.equal(r.status, 404);
}
assert.equal(calls.length, sent);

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

r = await get("/amate");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/amate/");

r = await get("/amate/ja/amate/?x=1");
assert.equal(r.status, 200);
assert.equal(calls.at(-1), "https://son-risa.github.io/amate/ja/amate/?x=1");

r = await get("/amate/ja");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/amate/ja/");

r = await get("/req-tools");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/req-tools/");

r = await get("/req-tools/ja/?x=1");
assert.equal(r.status, 200);
assert.equal(calls.at(-1), "https://son-risa.github.io/req-tools/ja/?x=1");

r = await get("/req-tools/ja");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/req-tools/ja/");

r = await get("/vicara");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/vicara/");

r = await get("/vicara/ja/?x=1");
assert.equal(r.status, 200);
assert.equal(calls.at(-1), "https://son-risa.github.io/vicara/ja/?x=1");

r = await get("/vicara/ja");
assert.equal(r.status, 301);
assert.equal(r.headers.get("location"), "https://docs.amate.ai/vicara/ja/");

// 頭が似ているだけの道は、製品の Pages でなくトップの Pages へ。
r = await get("/maynaex/");
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/maynaex/");
r = await get("/applex/");
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/applex/");
r = await get("/amatex/");
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/amatex/");
r = await get("/vicarax/");
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/vicarax/");
r = await get("/req-toolsx/");
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/req-toolsx/");
r = await get("/amate-apple/");
assert.equal(calls.at(-1), "https://son-risa.github.io/docs-amate-ai/amate-apple/");

r = await get("/idp/", "POST");
assert.equal(r.status, 405);

console.log("ok");
