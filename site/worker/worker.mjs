// docs.amate.ai: 道の頭ごとに、その製品の GitHub Pages へ回す。ほかの道は置き場の頁。
const ORIGIN = "https://son-risa.github.io";
const SITES = [
  { prefix: "/idp", repo: "/rust-idp" },
  { prefix: "/apple", repo: "/amate-apple" },
  { prefix: "/maynae", repo: "/maynae" },
];

const PLACEHOLDER = `<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>docs.amate.ai</title>
<style>body{font:16px/1.6 system-ui,sans-serif;margin:0;padding:15vh 16px;color:#1f2328;background:#fff;text-align:center}
a{color:#0b6e63}@media (prefers-color-scheme:dark){body{color:#e6edf3;background:#0d1117}a{color:#5cc8b8}}</style></head>
<body><p>Nothing is published here yet.</p><p><a href="/idp/">rust-idp documentation</a></p>
<p><a href="/apple/">amate for Apple platforms</a></p>
<p><a href="/maynae/">maynae</a></p></body></html>`;

export default {
  async fetch(request) {
    const url = new URL(request.url);
    if (request.method !== "GET" && request.method !== "HEAD") {
      return new Response("Method Not Allowed", { status: 405, headers: { allow: "GET, HEAD" } });
    }
    const site = SITES.find((s) => url.pathname === s.prefix || url.pathname.startsWith(s.prefix + "/"));
    if (!site) {
      return new Response(request.method === "HEAD" ? null : PLACEHOLDER, {
        status: 404,
        headers: { "content-type": "text/html; charset=utf-8", "cache-control": "public, max-age=300" },
      });
    }
    const { prefix, repo } = site;
    if (url.pathname === prefix) {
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
        headers.set("location", `${url.origin}${prefix}${target.pathname.slice(repo.length)}${target.search}${target.hash}`);
      }
    }
    headers.set("x-content-type-options", "nosniff");
    headers.set("referrer-policy", "strict-origin-when-cross-origin");
    return new Response(res.body, { status: res.status, statusText: res.statusText, headers });
  },
};
