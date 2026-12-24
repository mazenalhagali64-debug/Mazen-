# PHOENIX AI COUNCIL

**A small, provider-neutral council for collaborative AI work.**

PHOENIX sends one task to multiple AI providers, collects independent proposals, and asks each provider to review the other proposal. It returns the original answers and cross-reviews so a human can compare them.

> PHOENIX does not claim that AI reviews guarantee correctness. Review output is advisory; inspect and test generated work before using it.

## Why this project?

- One task, multiple independent perspectives.
- Separate provider adapters for OpenAI and Anthropic.
- Cross-review makes disagreements visible instead of hiding them.
- No API keys are stored in source code.
- Small Python package, command-line interface, and automated tests.

## Quick start

Requires Python 3.10+.

```bash
cd phoenix-ai-council
python -m venv .venv
# Windows: .venv\Scripts\activate
# macOS/Linux: source .venv/bin/activate
pip install -e ".[dev]"
```

Set at least one provider key:

```bash
# PowerShell
$env:OPENAI_API_KEY="your-key"
$env:ANTHROPIC_API_KEY="your-key"

# macOS/Linux
export OPENAI_API_KEY="your-key"
export ANTHROPIC_API_KEY="your-key"
```

Run the council:

```bash
phoenix-council "Design a safe backup strategy for a small project"
```

Use one provider by setting only its key. PHOENIX will run the available provider(s).

## Configuration

| Variable | Purpose | Default |
|---|---|---|
| `OPENAI_API_KEY` | OpenAI authentication | unset |
| `OPENAI_MODEL` | OpenAI model | `gpt-4.1-mini` |
| `ANTHROPIC_API_KEY` | Anthropic authentication | unset |
| `ANTHROPIC_MODEL` | Anthropic model | `claude-3-5-haiku-latest` |

Model availability and names depend on the provider account. Override defaults with environment variables.

## Safety and privacy

- API keys are read from environment variables and never printed.
- Task content is sent to whichever provider credentials you configure.
- Do not submit passwords, private keys, or sensitive personal information.
- Provider responses may be incorrect, incomplete, or unsafe. Human review remains required.
- The tool does not execute generated code or make repository changes.

## Development

```bash
pip install -e ".[dev]"
pytest
```

## Roadmap

- [x] OpenAI and Anthropic provider adapters
- [x] Independent proposals and cross-review
- [x] CLI and unit tests
- [ ] Streaming responses
- [ ] Local-model adapter
- [ ] Optional structured JSON reports
- [ ] Web dashboard after the core API stabilizes

## Contributing

Issues and pull requests are welcome. Please include tests for behavior changes and never commit API keys.

## License

MIT. See [LICENSE](LICENSE).
