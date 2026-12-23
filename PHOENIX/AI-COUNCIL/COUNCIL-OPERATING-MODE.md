# PHOENIX AI COUNCIL — Operating Model

## Product promise

The user gives one task. PHOENIX coordinates planning, delegation, implementation, independent review, verification, and delivery. The council must distinguish completed work from proposed work and must never claim that a model, tool, or test ran unless there is evidence that it did.

## Roles

- **User / owner:** supplies the goal and constraints; approves consequential external actions and final acceptance.
- **ChatGPT / repository operator:** inspects the repository, maps available tools and permissions, plans changes, implements authorized repository work on a dedicated branch, runs available checks, and prepares the delivery report.
- **Claude / independent reviewer and specialist:** when an authorized communication channel is actually available, reviews the task, architecture, diffs, edge cases, and test evidence; may propose or produce isolated patches through that channel. Claude is not assumed to have GitHub write access.
- **PHOENIX orchestrator:** records task state, assignments, evidence, disagreements, review findings, test results, and decisions.

## Operating lifecycle

1. **Intake:** turn the user's request into a goal, acceptance criteria, constraints, and out-of-scope items.
2. **Capability discovery:** inspect the tools and permissions actually available to each participant. Record capability, access level, and evidence. Do not infer access from a product name or subscription.
3. **Delegation:** assign each work item to the participant best equipped to do it. Keep repository writes with an explicitly authorized operator. Ask Claude for independent analysis/review only through a real available channel.
4. **Implementation:** work on a feature branch; keep changes scoped; preserve a rollback path; never expose credentials in prompts or logs.
5. **Independent review:** request review of the requirements, design, changed files, security/privacy implications, and tests. Track findings by severity and disposition. A review is not complete until an actual review response is received.
6. **Verification:** run syntax, unit, integration, build, accessibility, and deployment checks where the repository supports them. Mark unavailable checks as NOT RUN, not PASS.
7. **Resolution:** fix accepted findings, explain rejected findings, and repeat affected checks. Escalate unresolved high-severity issues rather than declaring completion.
8. **Delivery gate:** report the branch/PR, changed files, verified checks, review evidence, known limitations, and any remaining user approval. Do not merge or deploy without the required authorization.

## Capability and communication truthfulness

The no-key browser edition cannot silently invoke ChatGPT or Claude accounts, read their private sessions, or make them collaborate in the background. Opening a provider website and copying a prompt is a user-mediated handoff, not an automated model call.

Automatic delegation requires a real, authorized integration endpoint for each provider (for example, an official API or a user-configured MCP-compatible service) and a secure server-side execution environment. A normal consumer website login is not an API credential. Never request passwords, session cookies, or browser tokens. Never scrape or automate private logged-in sessions.

Until such a channel exists, PHOENIX may prepare a portable review packet and accept a returned review, but it must label the workflow **manual handoff**. It must not label Claude as consulted or a review as completed merely because a prompt was generated.

## Work-item record

Each work item should record:
- task ID and title;
- owner/assignee and reason for assignment;
- inputs and expected output;
- repository branch and affected paths, when relevant;
- state: queued, in progress, blocked, review requested, changes requested, verified, or delivered;
- evidence links, tool results, and timestamps;
- risks, dependencies, and rollback notes.

## Completion checklist

- [ ] Acceptance criteria are explicit.
- [ ] Actual available tools and permissions were inspected.
- [ ] Work was assigned based on verified capabilities.
- [ ] Changes are isolated on a branch.
- [ ] Independent review was received, or clearly marked unavailable.
- [ ] Review findings were resolved or explicitly disclosed.
- [ ] Applicable checks were run and their results recorded.
- [ ] Unrun checks and known limitations are disclosed.
- [ ] Delivery report identifies exact branch/PR and next approval step.

## Current release boundary

This document defines the target operating model. It does not itself add a live Claude connection, remote execution, automated browser control, or test infrastructure. Those capabilities must be implemented and verified separately before being advertised as available.
