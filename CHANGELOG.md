# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Until 1.0 the library schema may change
between minor versions; an older library is refused with a message rather than migrated.

## [Unreleased]

## [0.2.1] - 2027-01-01

### Changed

- Documentation checked against the code; `docs/concept.md` keeps only the principles and the roadmap.

### Fixed

- `list_jobs {status: "waiting"}` finds waiting jobs instead of returning nothing.
- `keys set EMBEDDINGS_API_KEY` is accepted.

## [0.2.0] - 2027-01-01

First release of this fork of [jutsuhq/ai-media-router](https://github.com/jutsuhq/ai-media-router).

### Added

- Plugins for Claude Code and Codex, and `npx -y github:hexadecimil/ownshot` for other MCP clients. The
  launcher downloads the release binary once and checks it against `SHA256SUMS`.
- OpenAI provider (GPT Image, generate and edit).
- Inline uploads, used for Gemini references, with a hosted upload when the request would be too large.
- Images are scaled down to the provider's `max_image_side` before upload.
- `list_uploads` and `delete_uploads` for the files a provider keeps, and the `|keep` placeholder suffix.
- Account sign-in: `ownshot login <provider>` and `logout <provider>` for specs with
  `[auth] type = "oauth"` (OAuth 2.1 with PKCE, discovery and client registration, a loopback callback).
  The session is stored like a key and refreshes itself; `list_keys` and `get_provider` show `signed_in`,
  `account` and the `login` command, and no tool takes a token.
- Spec steps that call a tool on a remote MCP server (`tool` + `arguments`) in `[submit]`, `[poll]`,
  `[auth_check]` and `[upload]`; `check_spec` reports `tool_problems` against the live tools when signed in.
- A built-in `higgsfield-account` provider: Higgsfield's MCP server with the signed-in account, paid in credits.

### Changed

- Renamed from AI Media Router to Ownshot: the command is `ownshot`, the variables are `OWNSHOT_HOME` and
  `OWNSHOT_TOKEN`, and the library lives in a new folder with `ownshot.db`. An existing library is not moved.
- Linux binaries run on glibc 2.35 and later (Ubuntu 22.04, Debian 12), instead of 2.39.

### Fixed

- Gemini video jobs report why they failed, so a blocked prompt is no longer taken for a retryable error.
- Hints show a command that runs when the program is not on `PATH`.
- Dependencies updated for published advisories in `serde_json` and `url`.
- A macOS keychain write longer than `security -i` accepts is refused with a `--store file` hint instead
  of storing a truncated value.

## [0.1.0] - 2026-11-01

First public release.

### Added

- One contract served three ways: MCP over stdio and streamable HTTP, REST under `/v1`, and a CLI.
- 43 built-in providers defined as TOML specs with recorded fixtures, plus `check_spec`, `save_spec` and
  `reset_spec` to validate and fix a provider whose API changed without a new release.
- A built-in `comfyui` provider for a self-hosted ComfyUI server.
- Jobs with a leased worker, retries and classified failures; batches; job chains with `{{job:<id>}}`
  placeholders; `cancel_job`.
- Reuse of identical generations instead of paying twice.
- Presets: a named provider, model and default input for a kind of task, so `generate {preset}` needs no
  price search; `search_prices` defaults to the providers the user has keys for.
- `keys set`, `keys list`, `keys test` and `keys remove`: keys are read from a hidden prompt or stdin, never
  through an agent, and stored in the OS keychain or a 0600 `config.toml`; a free `auth_check` per spec.
- Price catalog for video and image models, `estimate_cost`, offers and budgets with auto-estimates.
- Preflight checks and `doctor` before spending; a review gate and per-model stats.
- A local asset library on SQLite: references, collections, lineage, similarity search over embeddings,
  previews, collection export, ffprobe metadata and local ffmpeg edits.
- Provenance embedded in generated files and restored on import.
- Prompt blocks and recipes, served as MCP prompts; a recipe can hold a whole chain and run with one call.
- The agent skill `skills/ai-media-router/SKILL.md`, also served as the MCP resource `ai-media-router://guide`.
- `serve` refuses a non-loopback bind unless `AI_MEDIA_ROUTER_TOKEN` is set.
- CI on Linux, macOS and Windows with an end-to-end MCP check against emulated providers; release builds
  for five targets and a container image on GHCR.

[Unreleased]: https://github.com/hexadecimil/ownshot/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/hexadecimil/ownshot/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/hexadecimil/ownshot/releases/tag/v0.2.0
[0.1.0]: https://github.com/jutsuhq/ai-media-router/releases/tag/v0.1.0
