# Concept

Ownshot is generation and visual-memory infrastructure for AI agents. An agent should be able to:
- generate an image or a video with any provider the user pays for;
- find that result again weeks later;
- reuse it as a reference for the next generation.

All of this should work without the agent knowing where files live or how each provider's API works today.
How each part works is in the [reference](reference.md).

## Principles

1. **Agent first.** MCP is the primary interface; REST and CLI expose the same
   contract (`src/api/`). Every result says what to do next. Every error names
   the provider, the step, the spec file and the fix.
2. **Bring your own keys, no middleman.** Keys stay on the user's machine, in the OS
   keychain or in `<home>/config.toml` with mode 0600. They are set from a terminal
   (`ownshot keys set NAME`) and never pass through the agent conversation:
   no MCP or REST tool accepts a key value. Ownshot never resells or proxies
   through its own account.
3. **The agent chooses.** Prices from the catalog are shown, but there is no
   hidden "cheapest" routing or silent fallback, on purpose: the agent (or user) picks
   the provider and the model, so cost and quality are explicit decisions.
4. **Pass-through, not a lowest-common-denominator schema.** `model` and `input`
   go to the provider unchanged. A unified schema would always lag behind new
   model parameters; instead `get_provider` tells the agent what the provider
   expects.
5. **Providers are data.** One TOML file per provider. When an API changes, an
   agent reads the raw exchange, edits the spec, checks it against fixtures and
   saves an override: no rebuild, no restart (see [provider-spec.md](provider-spec.md)).
6. **Local first, nothing expires.** Provider result URLs die after hours or days
   (kie keeps files 14 days, WaveSpeed 7). Every output is downloaded at once into
   `<home>/assets/` and indexed in SQLite, so the library outlives any provider.

## Roadmap

1. Live verification of every provider spec against real responses.
2. Visual similarity through a multimodal embedding endpoint, and sqlite-vec once
   libraries outgrow a brute-force scan.
3. S3-compatible storage behind the same asset API.
4. Specs for image providers the catalog lists but Ownshot does not serve yet:
   Black Forest Labs, Recraft, Stability AI, Ideogram.
