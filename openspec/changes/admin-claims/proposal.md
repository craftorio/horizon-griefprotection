# Grief Protection: admin claims

## Why

The Craftorio Spawn mod (`craftorio/horizon-spawn`, the change `spawn-core` in `../horizon-vanillaworld`) builds a
spawn plaza when a world is made. The plaza must be safe: players may use its doors and its starter chest, but only
admins build or break there. The owner approved this as part of the spawn plan (open question 6 of
`spawn-core/proposal.md`, "The owner's answers (2026-12-04)": all as recommended, so "the admin claim").

Today Grief Protection cannot do this:

- Every claim has a player as its owner (`src/claims/mod.rs:30-31`). A player claim costs claim blocks
  (`src/claims/index.rs:148-155`), and the owner can build in it.
- No command makes a claim from the console. `/claim` is for players only (`src/game/commands.rs:78-90`).
- A player without trust cannot use the doors of a claim (`src/claims/rules.rs:36-42`), so a claim of the owner's own
  account would close the doors of the spawn to everybody.

A native mod cannot call the code of a WebAssembly mod. It can run a command with `run_command`, which runs as the
console at permission level 4 (`../horizon/crates/horizon-mod-vocab/src/host/services.rs:176-190`), and it can ask
whether a command exists with `command_info` (`services.rs:215-223`). So the link between the two mods is one
console command (`spawn-core/design.md`, D8).

## What changes

1. **An admin claim.** A claim whose owner is the server, not a player. Its owner UUID is 0 (design D1). It costs no
   claim blocks and has no smallest size. It cannot overlap another claim, as every claim.
2. **Who may do what in an admin claim.** Every player has access trust there: doors, trapdoors, gates, buttons,
   levers, pressure plates, beds, bells (the list of `src/kind.rs:6-23`). Every player may also open the chests,
   trapped chests and barrels there (`minecraft:chest`, `minecraft:trapped_chest`, `minecraft:barrel`), and every
   Lootr container (a block of the namespace `lootr:`). This follows the owner's answer 2 below. Nothing else is
   allowed without trust: no building, no other containers (furnaces, hoppers, shulker boxes...), no animals, no
   item frames, no signs, no flower pots. Admins (operators of level 2 or more, `src/game/mod.rs:162-168`) may do everything, as in
   every claim. An admin may still trust a player in an admin claim with the trust commands (they already allow an
   admin, `src/game/commands.rs:233-241`). Design D2.
3. **A command for admins and the console** (design D3):
   - `/adminclaim create <from> <to> [dimension]`: makes an admin claim with the corners `from` and `to` (each a
     column `x z`; `~` works for a player). Without a dimension: the player's dimension, or the overworld for the
     console. If an admin claim with exactly these corners is there already, nothing changes and the command says
     so (a second run is safe). An overlap is refused.
   - `/adminclaim list`: every admin claim: its id, dimension, corners and area.
   - Permission level 2 (as `/adjustbonusclaimblocks`, `src/game/commands.rs:21`). The console has level 4.
   - Each admin claim that is made or removed, and each refused create, is written to the server log.
4. **The other tools see admin claims.** The stick says that the land is the server's. A player whose claim overlaps
   an admin claim is told that the land is the server's. `/trustlist` in an admin claim names the server. An admin
   resizes an admin claim with the golden shovel, without claim blocks and without the smallest size. `/abandonclaim`
   by an admin removes it (it already allows admins, `src/game/commands.rs:156-166`), with its own message.
5. **Messages.** New messages in en, ru and uk (design D5). `src/lang.rs` is 373 lines, so the messages move into
   their own file to keep every file under 400 lines.
6. **The version** 0.4.0 (after 0.3.1). README and AGENTS.md describe admin claims and the command.

The saved file does not change: an admin claim is a claim with the owner 0 (design D4). `claims.json` stays format
version 2.

## How the Spawn mod uses it

This is the contract for `spawn-core` (its design D8). Grief Protection does not know the Spawn mod.

- The Spawn mod checks `command_info("adminclaim")`. When it is `Some`, it runs
  `adminclaim create <x1> <z1> <x2> <z2> minecraft:overworld` once, and records `claimed: true`.
- `run_command` answers `true` when the command ran, also when Grief Protection refused the claim: a mod command has
  no way to fail (`../horizon/crates/horizon-mod-vocab/src/hooks/run_mod_command.rs:14`, `out = "ran"`). The refusal
  is in the server log. If the Spawn mod wants the result, it uses `run_command_with_output` and reads the feedback
  line (`services.rs:192-214`).
- Without Grief Protection, `command_info("adminclaim")` is `None`, and the Spawn mod does not run it.

## Non-goals

- No admin-claim mode of the golden shovel (GriefPrevention's `/adminclaims`). The command with `~` covers an admin
  in game. Open question 4.
- No public trust level that an owner sets per claim (GriefPrevention's `/trust public`). The rule of an admin claim
  is fixed.
- No change for player claims. A chest or a Lootr container in a player's claim still needs container trust.
- No refill of a vanilla chest. The first player may take everything from it; a self-refilling chest can come later
  as its own change (the owner's answer 2).
- No subclaims, no claim inside a claim.
- No LitePerms permission. Admins are operators of level 2, as for the other admin commands (AGENTS.md, "Next" 1).
- No protection of the spawn from monsters or PvP. The Spawn mod lights the plaza (`spawn-core/design.md`, D8).
- No link in code to the Spawn mod or to Lootr. Grief Protection works without both; both work without it.

## Open questions for the owner

1. **What players may do in an admin claim.** The spawn plan said "public trust `container`" (`spawn-core/design.md`,
   D8). Container trust also lets every player open every chest and barrel, take flowers from pots, eat a cake, use
   item frames and armor stands, hurt animals, and click signs: a sign has a block entity, so it is a container here
   (`src/kind.rs:37-38`), and a click on a sign that is not waxed opens its text for editing in vanilla.
   *Recommended: access trust for everybody, and Lootr containers open to everybody* (what the brief asks: doors,
   gates, buttons and the starter chest). Then the spawn's signs are safe without wax.
2. **The starter chest without Lootr.** Without Lootr the starter chest is a vanilla `minecraft:chest` with a loot
   table, shared by all players (`../horizon-lootr/src/convert.rs:15-21` lists what Lootr replaces). Open it to
   everybody in an admin claim? *Recommended: no.* The first player would take the loot of everybody, and an open
   vanilla chest at the spawn is a place to steal from. The Spawn spec says "with Lootr" for this case (see the
   report to `spawn-core` below).
3. **Remove an admin claim from the console** (`/adminclaim remove <id>`)? *Recommended: no, not now.* An operator in
   game stands in it and runs `/abandonclaim`. Add it when a server without an operator in game needs it.
4. **An admin-claim mode for the golden shovel?** *Recommended: no* (non-goal). `/adminclaim create ~-32 ~-32 ~32 ~32`
   does the same for an admin in game.
5. **Trust in an admin claim.** An admin can `/trust` a builder in an admin claim today. Keep it? *Recommended: yes*:
   a builder can help with the spawn without being an operator. It needs no code.
6. **Size limits.** An admin claim has no smallest size and costs no claim blocks. Keep no largest size either?
   *Recommended: yes*, it is the admin's choice.

## For the Spawn change

- `spawn-core/design.md` D8 says "public trust level ... `container`". With the owner's answers 1 and 2, it is
  access trust plus chests, trapped chests, barrels and Lootr containers. The command name and arguments stay as D8 says.
- The scenario "A player uses the spawn" of `spawn-core/specs/spawn-protection/spec.md` (open a door or the starter
  chest) holds with Lootr and without it (the owner's answer 2). Without Lootr, the starter chest is shared: the
  first player can take its loot.

- Vanilla spawn protection (`spawn-protection` in `server.properties`, 16 by default) closes every block near the
  world spawn to players who are not operators, before Grief Protection sees the click. The server of the spawn
  plaza needs `spawn-protection=0`; the admin claim then does the protection (found in the game check, 2026-12-04).

## Horizon changes

None needed. One gap has a workaround: a mod command cannot tell `run_command` that it failed
(`hooks/run_mod_command.rs:14`). Workaround: Grief Protection writes the result to the log and to the command's
feedback; the Spawn mod reads it with `run_command_with_output` if it needs to. Nothing goes into
`docs/horizon-fork.md`.

## Impact

- `src/claims/mod.rs`, `src/claims/index.rs`, `src/claims/rules.rs`, `src/claims/tests.rs`: the admin claim and its
  rule.
- `src/kind.rs`: the Lootr containers. `src/tests.rs`: its tests.
- `src/game/admin.rs` (new): `/adminclaim`. `src/game/commands.rs`, `src/game/protect.rs`, `src/game/shovel.rs`:
  the admin claim in the messages, the resize, `/abandonclaim`, `/trustlist`.
- `src/lang.rs` and a new `src/lang/` messages file.
- `README.md`, `AGENTS.md`, `Cargo.toml`, `horizon-mod.toml`.
- The specs `claims`, `protection`, `claim-tool`.

## The owner's answers (2026-12-04)

1. Yes: access trust for everyone plus Lootr containers.
2. **Yes, unlike the recommendation:** without Lootr, the containers in an admin claim open for everyone too. If the
   first player takes everything, a self-refilling chest can come later as its own change.
3. to 6. As recommended (no console remove, no shovel mode, `/trust` works, no largest size); the owner may change
   them.
