"""Command-line entry point."""

from __future__ import annotations

import argparse
import sys

from .council import Council
from .providers import ProviderConfigurationError, configured_providers


def main() -> int:
    parser = argparse.ArgumentParser(
        prog="phoenix-council",
        description="Ask configured AI providers for independent proposals and cross-reviews.",
    )
    parser.add_argument("task", nargs="+", help="Task or question for the council")
    args = parser.parse_args()
    task = " ".join(args.task)

    try:
        providers = configured_providers()
        if not providers:
            parser.error(
                "Set OPENAI_API_KEY and/or ANTHROPIC_API_KEY before running the council."
            )
        reports = Council(providers).run(task)
    except ProviderConfigurationError as exc:
        print(f"Configuration error: {exc}", file=sys.stderr)
        return 2
    except Exception as exc:
        print(f"Council run failed: {exc}", file=sys.stderr)
        return 1

    for report in reports:
        print(f"\n{'=' * 72}\nPROVIDER: {report.provider}\n{'=' * 72}")
        print(report.proposal)
        if report.review:
            print(f"\n--- CROSS-REVIEW ---\n{report.review}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
