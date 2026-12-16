# ArchSketch

> Local-first codebase architecture explorer (project package/CLI currently named RepoAtlas).

ArchSketch scans TypeScript, JavaScript, and Python projects on your machine, resolves internal module dependencies, and generates:

- `ARCHITECTURE.md` with a Mermaid dependency diagram and module metrics.
- `repoatlas.html`, a self-contained searchable module explorer.

No API keys are required, and source files are processed locally.

## Requirements

- Node.js 20 or newer
- npm

## Quick start

From this directory:

```bash
npm install
npm run build
npm test
node dist/src/cli.js /path/to/your/project --out ./architecture-output
```

The published package name and executable are still `repoatlas` (not renamed to ArchSketch). If installing the CLI globally:

```bash
npm install -g repoatlas
repoatlas ./my-project --out ./docs
```

## Options

| Option | Description |
| --- | --- |
| `[directory]` | Target project (defaults to current directory) |
| `--out <dir>` | Output directory |
| `--ignore <dirs>` | Comma-separated directory names to skip |
| `--format <type>` | `both`, `md`, or `html` |
| `--max-file-size <bytes>` | Skip larger source files (default 2 MiB) |
| `--max-files <count>` | Maximum supported source files (default 100,000) |
| `-h, --help` | Show help |

## Current capabilities

- TypeScript, JavaScript, and Python source scanning.
- Relative JS/TS import resolution and basic Python module resolution.
- Dependency graph and circular-dependency reporting.
- Iterative cycle detection to avoid recursive call-stack limits.
- File-size and file-count safeguards.
- Root `.gitignore` pattern handling for common cases; this is not a complete implementation of Git's ignore semantics.
- Workflow templates are included under `.github/workflows/` for use if this folder is later made a standalone repository. GitHub does not automatically run workflows nested below the repository's root `.github/workflows/` directory.

## Development

```bash
npm install
npm run build
npm test
```

## Project layout

- `src/` — scanner, parser, graph algorithms, CLI and output generators.
- `tests/` — automated tests.
- `.github/workflows/` — CI and release publishing workflows.

## License

MIT. See [LICENSE](LICENSE).
