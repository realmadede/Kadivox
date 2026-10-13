# Releases (proposed)

## Release manifest

A JSON manifest served by the cloud, one entry per version:

- `version` (SemVer), `channel`, `released_at`, notes.
- `artifacts[]`: `os`, `arch`, `format`, `url` (R2-backed), `sha256`, `signature`, `available`.

Website downloads render only artifacts with `available: true`, verified. Mobile store links appear only once real store listings exist.

## Platforms and formats

| OS | Status | Formats (to be decided, OD-9) |
|---|---|---|
| Linux | First | e.g. AppImage/deb/rpm/tar.gz |
| Windows | Future | e.g. MSI/EXE |
| macOS | Future | e.g. signed, notarized DMG |
| Android / iOS | Future | Store distribution |

## Versioning

SemVer for desktop and mobile; protocol versioned separately with negotiated compatibility. No releases exist yet.
