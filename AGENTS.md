# AGENTS.md

## Web access rules

- **jwiec rate limit (owner rule 2026-12-31)**: every request to
  `https://jwiec.shutcm.edu.cn` must be spaced at least **11 seconds** apart or
  the server blocks the client. Enforced in code by `JwiecClient::throttle()`
  (`src/jwiec.rs`) — any new request path through the client must call it;
  never hit jwiec with ad-hoc scripts outside the client.

<!-- repo-wiki:start -->
## Project knowledge Wiki (generated)
Pages in `.qoder/wiki/` (read INDEX.md first):
- `.qoder/wiki/data.md`
- `.qoder/wiki/docs.md`
- `.qoder/wiki/input.md`
- `.qoder/wiki/overview.md`
- `.qoder/wiki/public.md`
- `.qoder/wiki/root.md`
- `.qoder/wiki/scripts.md`
<!-- repo-wiki:end -->
