"""Task orchestration and cross-review."""

from __future__ import annotations

from dataclasses import dataclass

from .providers import Provider


@dataclass(frozen=True)
class AgentReport:
    provider: str
    proposal: str
    review: str | None = None


class Council:
    def __init__(self, providers: list[Provider]) -> None:
        if not providers:
            raise ValueError("At least one provider is required")
        self.providers = providers

    def run(self, task: str) -> list[AgentReport]:
        if not task.strip():
            raise ValueError("Task must not be empty")

        system = (
            "You are a careful technical assistant. State assumptions, explain uncertainty, "
            "and do not claim tests were run unless they actually were."
        )
        proposals: list[AgentReport] = []
        for provider in self.providers:
            answer = provider.complete(system=system, prompt=task)
            proposals.append(AgentReport(provider=provider.name, proposal=answer))

        if len(proposals) == 1:
            return proposals

        reviewed: list[AgentReport] = []
        for index, report in enumerate(proposals):
            reviewer = self.providers[(index + 1) % len(self.providers)]
            review_prompt = (
                "Review the following proposal for factual errors, missing assumptions, "
                "risks, and practical improvements. Be specific. Do not rewrite it wholesale.\n\n"
                f"Original task:\n{task}\n\n"
                f"Proposal from {report.provider}:\n{report.proposal}"
            )
            review = reviewer.complete(
                system="You are an independent reviewer. Be candid, precise, and constructive.",
                prompt=review_prompt,
            )
            reviewed.append(
                AgentReport(
                    provider=report.provider,
                    proposal=report.proposal,
                    review=f"Reviewed by {reviewer.name}:\n{review}",
                )
            )
        return reviewed
