<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-wordmark-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/logo-wordmark-light.svg">
    <img alt="Ownshot" src="docs/assets/logo-wordmark-light.svg" width="260">
  </picture>
</h1>

<p align="center">
  <strong>Seedance, Kling, Veo and Nano Banana from Claude or Codex.<br>Your keys, no subscription, no GPU.</strong>
</p>

<p align="center">
  <a href="https://github.com/hexadecimil/ownshot/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/hexadecimil/ownshot/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/hexadecimil/ownshot/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/hexadecimil/ownshot?sort=semver"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
  <a href="https://modelcontextprotocol.io"><img alt="MCP server" src="https://img.shields.io/badge/MCP-server-14B8A6.svg"></a>
</p>

An open-source MCP server that lets Claude, Codex, Cursor or any MCP client generate images and video with 40+ providers. The agent compares prices, stays within a budget, and gets every result as a local file it can reuse as a reference or chain into the next shot. You pay each provider directly, with your own keys.

<p align="center">
  <img alt="A photo of a trail shoe on a garage floor becomes three shots of a runner wearing it on a misty ridge, for $1.62" src="docs/assets/demo.webp" width="760">
</p>

<p align="center"><sub>Real outputs from Nano Banana and Gemini Omni Flash, waiting time cut. The shoe is invented.</sub></p>

## Quick start

**1. Install** (needs [Node.js](https://nodejs.org) 18 or later; the binary is downloaded on first use).

Claude Code:

```bash
claude plugin marketplace add hexadecimil/ownshot
claude plugin install ownshot@ownshot
```

Codex:

```bash
codex plugin marketplace add hexadecimil/ownshot
codex plugin add ownshot@ownshot
```

opencode:

```bash
opencode mcp add ownshot -- npx -y github:hexadecimil/ownshot mcp
```

Claude Desktop, Cursor and other clients with an `mcpServers` block:

```json
{
  "mcpServers": {
    "ownshot": {
      "command": "npx",
      "args": ["-y", "github:hexadecimil/ownshot", "mcp"]
    }
  }
}
```

<details>
<summary>Without Node.js</summary>

Take a binary from the [releases page](https://github.com/hexadecimil/ownshot/releases) (Linux, macOS, Windows), build it with Rust 1.89 or later, or run the container (`/data` holds the library):

```bash
cargo install --git https://github.com/hexadecimil/ownshot
docker run -i --rm -v ownshot:/data -e KIE_API_KEY ghcr.io/hexadecimil/ownshot
```

Then register the command `ownshot mcp` in your client, with the binary's full path if the client does not see your shell's `PATH`.

</details>

**2. Add a key.** Ask your agent which keys are missing: it gives you the command to run in a terminal. The value is read from a hidden prompt and never goes through the agent.

```bash
npx -y github:hexadecimil/ownshot keys set FAL_KEY
```

**3. Ask.** For example: "find the cheapest Seedance 2.5 offer at 720p among my providers and make a 5-second clip of a paper boat on a rainy street".

## Why

| Without it | With Ownshot |
|---|---|
| Every provider has its own API, auth, polling and output format | One `generate` → `get_job` loop for all of them; providers are TOML files |
| Result URLs expire after hours or days | Every output is downloaded at once, content-hashed, indexed, previewed |
| The agent forgets what it made last week | Full-text and similarity search, history, lineage graph, per-model stats |
| A character or product drifts between shots | Named references fed into every generation with `{{ref:name}}` |
| "$5 budget" is a promise in a prompt | Budgets refuse a job before it is submitted, from real price estimates |
| An API change breaks the integration until a release | The agent reads the raw exchange, fixes the spec, saves it live |

## Supported providers

45 built-in provider specs (Higgsfield has two, ComfyUI is your own server), each a TOML file in [`providers/`](providers), most with recorded fixtures. `ownshot providers` lists them with the env vars each one still needs.

| Kind | Providers (key) |
|---|---|
| Inference platforms and API aggregators | fal.ai (`fal`), Replicate (`replicate`), Runware (`runware`), WaveSpeedAI (`wavespeed`), kie.ai (`kie`), OpenRouter (`openrouter`), Vercel AI Gateway (`vercel`), Together AI (`together`), DeepInfra (`deepinfra`), Novita AI (`novita`), SiliconFlow (`siliconflow`), Segmind (`segmind`), Atlas Cloud (`atlascloud`), each::labs (`eachlabs`), AI/ML API (`aimlapi`), 302.AI (`ai302`), APIMart (`apimart`), CometAPI (`cometapi`), EvoLink (`evolink`), PiAPI (`piapi`), ModelsLab (`modelslab`), Makernice (`makernice`), Pollo AI (`pollo`), Sume (`sume`), Unifically (`unifically`), Yir (`yir`), Higgsfield (`higgsfield`; `higgsfield-account` signs in to the account and pays in credits), Comfy Router partner models (`comfy`) |
| Model makers' own APIs | BytePlus ModelArk (`byteplus`) and Volcengine Ark (`volcengine`) for Seedance and Seedream, Kling (`kling`), Gemini API (`gemini`) for Gemini Omni and Nano Banana, Google Vertex AI (`vertex`) for Veo, Imagen and Nano Banana, Alibaba Cloud Model Studio (`alibaba`, `alibaba-cn`) for Wan, MiniMax Hailuo (`minimax`), Runway (`runway`), Luma (`luma`), LTX (`ltx`), PixVerse (`pixverse`), Vidu (`vidu`), xAI Grok Imagine (`xai`), OpenAI GPT Image (`openai`) |
| Self-hosted | ComfyUI (`comfyui`): your own server or a rented GPU, any workflow in API format, 0 USD per job |

Models are not a fixed list: `model` goes to the provider as written, so a model a provider adds today works today. `get_provider` shows the model id format and an example call. Specs not yet checked against a live response say so in their `notes`; live verification of every spec is on the [roadmap](docs/concept.md#roadmap).

## Documentation

- [Reference](docs/reference.md): keys, tools, placeholders, recipes, budgets, errors, architecture
- [Provider specs](docs/provider-spec.md): add or fix a provider
- [Concept](docs/concept.md): principles and roadmap
- [Contributing](CONTRIBUTING.md)

## License

MIT, see [LICENSE](LICENSE). Fork of [jutsuhq/ai-media-router](https://github.com/jutsuhq/ai-media-router).
