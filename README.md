<img src="brand/logo/png/lockup-horizontal-on-light.png" alt="PixAlbum" width="360">

_Design. Arrange. Cherish._

A local-first desktop app for designing print-ready photo albums for weddings and other events. It picks the best photos with on-device AI, designs spreads from event-aware templates, exports at original quality for professional printing, and lets Claude Code co-design albums through a built-in MCP server.

**Status:** planning and brand done ([brand guide](brand/brand-guide.md)). Now: Step 2, the app skeleton. See [docs/STATUS.md](docs/STATUS.md).

## Docs

| File                                                                         | What it holds                                              |
| ---------------------------------------------------------------------------- | ---------------------------------------------------------- |
| [docs/ACTION_PLAN.md](docs/ACTION_PLAN.md)                                   | Step-by-step roadmap and milestones                        |
| [docs/STATUS.md](docs/STATUS.md)                                             | Current step and session handoff                           |
| [docs/steps/](docs/steps/)                                                   | Detailed spec per step (written when the step starts)      |
| [docs/product/feature-spec.md](docs/product/feature-spec.md)                 | All features by module and priority                        |
| [docs/product/events-and-templates.md](docs/product/events-and-templates.md) | Event blueprints, styles, template model                   |
| [docs/architecture/tech-stack.md](docs/architecture/tech-stack.md)           | Technology choices and why                                 |
| [docs/architecture/system-design.md](docs/architecture/system-design.md)     | Modules, data model, quality pipeline, performance budgets |
| [docs/architecture/mcp-design.md](docs/architecture/mcp-design.md)           | Claude Code integration with low token use                 |
| [docs/architecture/licenses.md](docs/architecture/licenses.md)               | Licence register for libraries and AI models               |
| [docs/research/market-research.md](docs/research/market-research.md)         | Competitors, culling tools, print specs                    |

## Stack

Tauri 2 · Rust core · React + TypeScript · Skia (CanvasKit + skia-safe) · ONNX Runtime · SQLite · MCP (rmcp)
