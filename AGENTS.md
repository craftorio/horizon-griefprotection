# AGENTS.md

Grief Protection (`grief_protection`): land claims for Horizon servers (Minecraft 26.3 in Rust, our fork
`craftorio/horizon`), inspired by GriefPrevention. A WebAssembly server mod (`side = "server"`).

## Layout

No Rust file is longer than 400 lines (`scripts/max-lines.sh`, part of `make check`).

- `src/claims/`: the claims and their rules, without the game: `mod.rs` (a claim, the trust levels),
  `index.rs` (all claims with an index by chunk, the bonus claim blocks; adding and resizing refuse overlaps,
  small claims and missing claim blocks), `rules.rs` (who may do what), `blocks.rs` (the claim blocks a player
  earned, the play time from the statistics). Tested in `tests.rs`.
- `src/tool.rs`: the golden shovel's states and clicks, and the columns of a border, without the game.
- `src/outside.rs`: what may come into a claim from outside (fluids, fire, pistons, explosions, mobs), without the
  game. `src/tests.rs` tests both.
- `src/body.rs`: who may open a body of Knockout (`craftorio/horizon-knockout`), from the entity's tags and type,
  without the game. `src/tests.rs` tests it. The tag names are Knockout's (its `src/game/bodies.rs`).
- `src/lang.rs`: the languages and the colours of the messages; `src/lang/messages.rs`: the texts in en, ru and uk.
- `src/kind.rs`: what a right click on a block is (access or container), and the containers that are open in an
  admin claim.
- Admin claims: a claim with the owner `claims::SERVER` (0). Tested in `src/claims/admin_tests.rs`.
- `src/store.rs`: `claims.json` in the world's data folder (format version 2; reads 1).
- `src/config.rs`: `grief_protection.toml`.
- `src/game/`: the hooks' way to the rules. `mod.rs` (the state: claims, settings, each player's language, tool,
  borders), `protect.rs` (players in a claim), `outside.rs` (the hooks of `crate::outside`), `shovel.rs` (the
  claim tool), `borders.rs` (`show_block`), `commands.rs`, `admin.rs` (`/adminclaim`). `src/lib.rs`: the hooks only.

## Next

1. The admin permission from LitePerms (`craftorio/horizon-liteperms`) when the two can link.
2. The limits of the hooks in the README ("Limits of the Horizon hooks"), if Horizon adds what they need.

## Building and shipping

As for `craftorio/horizon-carry`: the mod API is `../horizon/crates/horizon-mod-api`, the WebAssembly build is
made inside a Horizon checkout (`.github/workflows/release.yml`, or craftorio-launcher's `make horizon-mods`), and
a release is a tag `v<version>`. The package holds only `Cargo.toml`, `horizon-mod.toml` and `src/`.
The release is built against plain upstream Horizon at `HORIZON_UPSTREAM_COMMIT` (`scripts/ci-sources.sh`; the
workflow is the same as in the other wasm mods): the releases are for the community, and upstream refuses a package
that calls our fork's own functions (the owner, 2026-12-10). `HORIZON_COMMIT` stays the pin of our fork. `.github/workflows/upstream-watch.yml` builds against the newest upstream main every 3 days and fails when it breaks (`scripts/ci-upstream-report.sh` writes the verdict); it never moves the pin.

## Rules

- All documentation is in Simplified English (in the spirit of ASD-STE100): `AGENTS.md`, `README.md`, doc
  comments and comments in code, commit messages. Short sentences, one idea in each. Common words, and one word
  for one thing. Active voice. No idioms.
- Test a change of the rules in `src/claims/tests.rs`.
- Checks before finishing: `make check`. `make hooks` once per clone: `pre-commit` runs the checks,
  `commit-msg` rejects a `Co-authored-by` trailer.
- Commit only when asked. Never add `Co-Authored-By` (or any other AI attribution line) to commit messages.

## Work by OpenSpec

Make changes through [OpenSpec](https://github.com/Fission-AI/OpenSpec) where you can (the owner's rule,
2026-11-27):

- A change of behaviour starts as an OpenSpec change in `openspec/changes/<change-id>/`: `proposal.md` (why, what,
  non-goals), `design.md` when the how needs a decision, `tasks.md`, and the spec deltas (`/opsx:propose`, or
  `openspec change` and the files by hand). Agree the proposal with the owner before the code.
- Do the work by its tasks (`/opsx:apply`), and tick each task when it is done.
- When the change is shipped, archive it (`/opsx:archive`): its spec deltas go into `openspec/specs/`, which says
  what the project does now.
- `openspec validate --strict` before a commit of a change.
- A small fix (a typo, a one-line bug, a version bump) needs no change.
- `openspec/` and `.claude/` (the `/opsx` commands, made by `openspec init --tools claude`) are committed; only
  `.claude/settings.local.json` stays local.

## Agents

`.claude/agents/` has the agents `researcher` (Sonnet), `spec-writer` and `coder` (Opus). They follow
`../craftorio-launcher/docs/agent-rules.md`; craftorio-launcher's `scripts/agents-sync.sh` keeps them the same everywhere.
