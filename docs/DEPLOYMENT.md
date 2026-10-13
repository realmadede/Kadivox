# Deployment (proposed)

- **Web:** Next.js deployed to Cloudflare (Workers/Pages-compatible adapter; to be verified).
- **Cloud:** Cloudflare Workers; Durable Object namespace for live relay; D1 database with versioned migrations; R2 bucket for installers.
- **Secrets:** Cloudflare secrets/bindings only; never committed.
- **Environments:** local, staging, production, separate D1/R2 resources.
- **CI:** GitHub Actions in `.github/workflows` (none yet).
- **Releases:** see [RELEASES.md](RELEASES.md).

Nothing is deployed.
