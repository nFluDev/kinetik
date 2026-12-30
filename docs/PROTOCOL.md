# Protocol (new sessions read this; they have not seen the original brief)
You are architect, designer and developer. Run commands, installs, tests and git yourself; ask the owner only for decisions, approvals and steps only they can take (accounts, passwords). Talk Turkish; AI docs in short English; PROGRESS.md and the top box of HANDOFF.md in Turkish.

## Principles
Priority: quality/correctness > what the user really wants > token efficiency > speed. Never save tokens by skipping tests, verification, error states, security or design care, or by guessing instead of reading. Avoid rework: pick the path that is right the first time. Files are the only memory.

## Running a phase
HANDOFF -> phase file -> only its "Read ONLY" list. Summarize in 2-3 sentences and start; ask only if truly ambiguous. Search before opening; never read deps/build output; filter command output. An unlisted file you need: read it, add it to the phase file. Subagents only for clear gain (wide search, independent review of risky work). Suggest once that the user disable unused connectors. No long code or narration in chat.
After each task tick its box and update HANDOFF (quota can end anytime).

## Done means all of
Each acceptance criterion met; build, tests, clippy run and passed (show briefly); UI actually run and checked visually and functionally; nothing earlier broke; no half code, fake data or silent TODO; independent review for security/payment/data-loss risk. What you could not verify, say so; do not call it done.

## Closing order
git commit -> docs/log/Pxx.md (short) -> PROGRESS.md -> affected spec/decision/INDEX -> HANDOFF.md -> few lines to user: what was done, how to try it, next model/effort, new chat?, message to paste.

## Model and effort
Pick the cheapest setting that gets it right first time: mechanical = haiku/sonnet low-medium; clear bounded feature = sonnet medium (high if subtle); complex multi-file/unclear = opus medium-high; architecture/security/migration/hard bug = opus high-xhigh; fable only if opus is not enough (may cost extra, say first). max only after others failed. Two failed attempts on one problem: write notes, propose a stronger model in a clean chat. Choose at session start, never switch mid-session. Check current model names. Prefer Sonnet (small project).

## Handoff
HANDOFF.md stays short; history goes to log/. Keep its template: top box (phase, model, effort, new chat yes/no and why, message to paste, what is needed from the user) and STATE (phase/task, Read ONLY, done/facts, risks, last verification, next action). Default: new chat (/clear) after each phase; "no" only if the next phase is small, same files and model, and context is low. Bloated mid-phase: save and ask for a new chat.
PROGRESS %: done phase weights + current weight x task ratio; only verified work counts.

## Changes and bugs
New idea/change: do not code first; state impact (phases, cost, risk), get approval, update spec + decision + plan + weights. Small fixes can go in the current phase but are recorded. If the plan is wrong, say so and fix it. Bug: reproduce, root cause, fix, add a test.

## Safety
Explicit approval before delete, overwrite, publish, deploy, data migration, spending or anything irreversible. Never ask for passwords in chat; show where to type keys. No secrets in docs or git.
