# Landing Page

A Vite and TypeScript static site suitable for Cloudflare Pages static hosting. `/` is the visual foundation and simulated capsule preview; `/download` lists the three initial targets with disabled actions. Both routes build as static output. Other planned routes (`/security`, `/privacy`, `/docs`, `/pricing`, and `/changelog`) are not implemented yet. The official Kadivox monogram/app icon copies are under `public/branding/`; the favicon is monogram-only. The official Golos Text variable font and its SIL OFL notice are bundled under `public/fonts/`. No credentials, deployment configuration, API connections, or product integrations are included.

Run `npm ci`, then `npm run dev` for local development or `npm run build` to type-check and build into `dist/`.
