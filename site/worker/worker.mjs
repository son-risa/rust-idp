// docs.amate.ai: 道の頭ごとに、その製品の GitHub Pages へ回す。ほかの道はすべてトップの Pages（docs-amate-ai）へ。
const ORIGIN = "https://son-risa.github.io";
const SITES = [
  { prefix: "/idp", repo: "/rust-idp" },
  { prefix: "/apple", repo: "/amate-apple" },
  { prefix: "/maynae", repo: "/maynae" },
  { prefix: "/amate", repo: "/amate" },
  { prefix: "/req-tools", repo: "/req-tools" },
  { prefix: "/vicara", repo: "/vicara" },
];
// SITES のどれにも当たらない道。/ も 301 せずにそのまま回し、知らない道には Pages の 404.html が返る。
const ROOT = { prefix: "", repo: "/docs-amate-ai" };

export default {
  async fetch(request) {
    const url = new URL(request.url);
    if (request.method !== "GET" && request.method !== "HEAD") {
      return new Response("Method Not Allowed", { status: 405, headers: { allow: "GET, HEAD" } });
    }
    // 符号化した / や \ は URL の正規化を抜けて上流へ渡り、GitHub の誤りの頁が docs.amate.ai の名で出るので断る。
    if (/%2f|%5c/i.test(url.pathname)) {
      return new Response(null, { status: 404 });
    }
    const site = SITES.find((s) => url.pathname === s.prefix || url.pathname.startsWith(s.prefix + "/"));
    const { prefix, repo } = site ?? ROOT;
    if (site && url.pathname === prefix) {
      return Response.redirect(`${url.origin}${prefix}/${url.search}`, 301);
    }
    const upstream = ORIGIN + repo + url.pathname.slice(prefix.length) + url.search;
    const res = await fetch(upstream, { method: request.method, redirect: "manual" });
    const headers = new Headers(res.headers);
    const loc = headers.get("location");
    if (loc) {
      // Pages の末尾の / を足す転送などを、docs.amate.ai の道へ書き換える。
      const target = new URL(loc, upstream);
      if (target.origin === ORIGIN && (target.pathname === repo || target.pathname.startsWith(repo + "/"))) {
        headers.set("location", `${url.origin}${prefix}${target.pathname.slice(repo.length) || "/"}${target.search}${target.hash}`);
      }
    }
    headers.set("x-content-type-options", "nosniff");
    headers.set("referrer-policy", "strict-origin-when-cross-origin");
    return new Response(res.body, { status: res.status, statusText: res.statusText, headers });
  },
};
