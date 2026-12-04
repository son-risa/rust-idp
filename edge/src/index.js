// id-staging.amate.ai の前に置く Worker。TLS は Cloudflare で終え（ゾーンの最低の版は 1.2）、要求を Cloud Run の
// rust-idp-staging へそのまま流す。Cloud Run からは送り手が Cloudflare に見えるので、送り手の IP を x-edge-client-ip で
// 渡す。rust-idp は x-edge-secret が EDGE_PROXY_SECRET と一致したときだけそれを使う。
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const upstream = new URL(url.pathname + url.search, env.UPSTREAM);

    const headers = new Headers(request.headers);
    headers.delete("host");
    const ip = request.headers.get("cf-connecting-ip");
    if (ip) {
      headers.set("x-edge-client-ip", ip);
    } else {
      headers.delete("x-edge-client-ip");
    }
    headers.set("x-edge-secret", env.EDGE_PROXY_SECRET);

    // redirect は追わず、Location も Set-Cookie もそのまま返す（rust-idp は URL を ORIGIN から作る）。
    return fetch(upstream, {
      method: request.method,
      headers,
      body: request.body,
      redirect: "manual",
    });
  },
};
