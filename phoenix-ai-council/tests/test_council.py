from phoenix_council.council import Council


class FakeProvider:
    def __init__(self, name: str, response: str) -> None:
        self.name = name
        self.response = response
        self.calls: list[tuple[str, str]] = []

    def complete(self, *, system: str, prompt: str) -> str:
        self.calls.append((system, prompt))
        return self.response


def test_single_provider_returns_proposal_without_review() -> None:
    provider = FakeProvider("Mock", "proposal")
    reports = Council([provider]).run("Build a safe feature")

    assert len(reports) == 1
    assert reports[0].proposal == "proposal"
    assert reports[0].review is None
    assert len(provider.calls) == 1


def test_two_providers_cross_review_each_other() -> None:
    first = FakeProvider("First", "first proposal")
    second = FakeProvider("Second", "second proposal")
    reports = Council([first, second]).run("Explain a design")

    assert [report.provider for report in reports] == ["First", "Second"]
    assert "Reviewed by Second" in (reports[0].review or "")
    assert "Reviewed by First" in (reports[1].review or "")
    assert len(first.calls) == 2
    assert len(second.calls) == 2


def test_empty_task_is_rejected() -> None:
    provider = FakeProvider("Mock", "unused")
    try:
        Council([provider]).run("  ")
    except ValueError as exc:
        assert "empty" in str(exc)
    else:
        raise AssertionError("Expected empty task to be rejected")


def test_empty_provider_list_is_rejected() -> None:
    try:
        Council([])
    except ValueError as exc:
        assert "provider" in str(exc)
    else:
        raise AssertionError("Expected missing provider to be rejected")
