# Agent Integrations

## Adapter model

Each supported agent has a desktop adapter exposing a common internal interface: discover sessions, observe events, surface permission requests and questions, submit decisions/answers, cancel. Adapters use only documented/supported interfaces and are enabled only after verification. Unsupported agents are not integrated.

## Early feasibility: first candidate agent — Claude Code (candidate, not yet confirmed by the user, OD-2)

**Method and limits:** one web search (secondary sources) on 2026-10-13. Claude Code is not installed on this machine (checked `which claude`), so nothing was tested. **Nothing below is verified; no feasibility is claimed.** Primary documentation must be read and a real test run before any decision.

| Question | Finding | Status |
|---|---|---|
| Documented integration interface exists? | Sources indicate Claude Code hooks (including `PermissionRequest`, `PreToolUse`) and a Claude Agent SDK with a `canUseTool` callback. | Unverified (secondary sources) |
| Real permission requests observable? | `PermissionRequest` hook reportedly fires when a permission dialog would show. | Unverified, untested |
| Responses submittable? | Hooks can reportedly return allow/deny decisions; SDK callback returns allow/deny. | Unverified, untested |
| Questions answerable? | `AskUserQuestion` reportedly handled via hook `updatedInput` (from v2.1.85 per source) or SDK callback. | Unverified, version-dependent |
| Sessions monitorable? | Not established. Hooks give events; session discovery for already running interactive sessions unknown. | Unknown |
| Stable and supported? | Hooks/SDK appear documented, but the rapid version changes noted suggest instability risk. | Unknown |
| Requires modifying user agent config? | Hooks are configured in the user's Claude Code settings, so likely yes (needs explicit consent and reversible install). The SDK route instead launches agent sessions under Kadivox, which doesn't cover existing sessions. | Likely; unverified |

**Open risks:** hook approval blocking the terminal prompt vs. running in parallel with it; timeouts; handling sessions not started by Kadivox; terms of use.

**Next step (separate authorized phase):** read primary docs, install the agent, build a throwaway probe observing a real permission request, and record evidence here.
