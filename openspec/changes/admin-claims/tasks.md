## 1. The rules (no game)

- [ ] 1.1 `src/claims/mod.rs`: `SERVER: u128 = 0` and `Claim::is_admin()`. `trust_of`: in an admin claim, a player
  with no trust there has `Trust::Access`. Check: a test in `src/claims/tests.rs` (no trust: access, not container or
  build; a trusted player keeps their level).
- [ ] 1.2 `src/claims/index.rs`: `Limits::none()` and `Claims::add_admin` (overlap check only). Check: tests (no
  claim blocks, one column is allowed, an overlap is refused both ways; `of_owner` and `used_by` of a player do not
  see an admin claim).
- [ ] 1.3 `src/claims/index.rs`: find the admin claim of a dimension with exact corners (for "already there").
  Check: a test.
- [ ] 1.4 `src/kind.rs`: `public_container(id)` (`minecraft:chest`, `minecraft:trapped_chest`, `minecraft:barrel`,
  the namespace `lootr:`). `src/claims/rules.rs`: the action of a click after the admin-claim rule (a public
  container in an admin claim needs access). Check: tests (a chest, a barrel and a Lootr chest open in an admin
  claim and closed in a player's claim; a furnace, a sign and a flower pot closed in both).
- [ ] 1.5 `src/outside.rs` needs no change. Check: a test that water crosses between two admin claims and stops between
  an admin claim and a player's claim.
- [ ] 1.6 `src/store.rs` needs no change. Check: a test that a file with an admin claim is saved and read back as
  version 2.

## 2. Messages

- [ ] 2.1 Move the `messages!` table from `src/lang.rs` to `src/lang/messages.rs`. Check: `make check` (the line
  limit and the tests of `lang`).
- [ ] 2.2 The keys of design D5 in en, ru and uk; their kinds (refusal, done, info). Check: the test
  `every_message_has_three_texts_with_the_same_places`.

## 3. The game

- [ ] 3.1 `src/game/admin.rs`: `adminclaim create <from:column_pos> <to:column_pos> [dimension:dimension]` and
  `adminclaim list`, level 2; the default dimension; "already there"; the reply and a log line. `commands::usages`
  and `commands::run` send `adminclaim` there. Check: in game (task 4.3).
- [ ] 3.2 `src/game/protect.rs`: the block id goes to the rule of task 1.4; a refusal in an admin claim says
  `ServerLand` (also for a Knockout body). Check: in game.
- [ ] 3.3 `src/game/shovel.rs`: the stick and a shovel click say `OwnedByServer`; an overlap with an admin claim says
  `OverlapsServer`; the resize of an admin claim uses `Limits::none()` and says `AdminResized`. Check: in game.
- [ ] 3.4 `src/game/commands.rs`: `/abandonclaim` of an admin claim says `AdminRemoved` and logs it; `/trustlist`
  says `TrustListServer`. Check: in game.

## 4. Docs, version, checks

- [ ] 4.1 `README.md` (admin claims, the command table, what players may do there) and `AGENTS.md` (the layout:
  `src/game/admin.rs`, `src/lang/messages.rs`). The version 0.4.0 in `Cargo.toml` and `horizon-mod.toml`.
- [ ] 4.2 `make check` (line limit, fmt, clippy `-D warnings`, tests). `openspec validate --strict`.
- [ ] 4.3 In game, on a local dedicated server in `../horizon-work/` with Lootr, the WebAssembly build of this mod
  (craftorio-launcher's `make horizon-mods`): the console runs `adminclaim create -32 -32 31 31`; in it, a
  non-operator opens a door, a gate, a button, a Lootr chest, a vanilla chest and a barrel; cannot break, place,
  open a furnace, edit a sign, hit a sheep or empty a lava bucket; the refusal is in the player's language. An operator builds. The stick,
  `/trustlist`, `/adminclaim list`. A player's `/claim` next to it is refused with `OverlapsServer`. Restart: the
  claim is there; the same `create` again changes nothing. An operator resizes it with the golden shovel and removes
  it with `/abandonclaim`. Screenshots in `../horizon-work/screenshots/92-admin-claims/`.
- [ ] 4.4 In game, without Lootr and without the Spawn mod: Grief Protection starts, a player's claim works as before,
  `adminclaim` works. Also check that `command_info("adminclaim")` sees the command of this WebAssembly mod: run it
  with the Spawn mod when that is ready, or note it for the Spawn change (its tasks 7.2 and 7.3).
- [ ] 4.5 Ship as a tag `v0.4.0` (the main session); then the dev server takes the new `grief_protection.hmod`, and
  an operator checks one admin claim there.
