# Design: admin claims

## D1. Who owns an admin claim

| Option | How | For | Against |
|---|---|---|---|
| **A. Owner 0** | `pub const SERVER: u128 = 0` in `src/claims/mod.rs`; an admin claim is a claim with `owner == SERVER` | No new field, `claims.json` stays version 2. The rules that compare owners work as they are: water and pistons cross between two admin claims and stop at a player's claim (`src/outside.rs:7-14`). `of_owner` and `used_by` of a player never see an admin claim (`src/claims/index.rs:120-127`), so `/abandonallclaims` and `/claimslist` leave it alone | One magic value. Code that shows an owner's name must ask for it first |
| B. A field `admin: bool` | A new field with `#[serde(default)]` | Clear in the file | The owner field still needs a value; two ways to say one thing; every owner comparison must know the field |

**Choice: A.** A Minecraft UUID is never 0: an online UUID is version 4, an offline one is version 3 (MD5 of
`OfflinePlayer:<name>`). `Claim::is_admin()` names the test, so no other code compares with 0.

An old version of the mod (0.3.x) reads a file with an admin claim as a claim of the player 0. Nobody is that player,
so the old version protects it from everybody but admins. So a downgrade is safe.

## D2. What players may do in an admin claim

| Option | Players without trust may | Against |
|---|---|---|
| A. Public trust `container` (the spawn plan's first idea) | Doors, buttons, every container, animals, item frames, armor stands, signs, flower pots, cake | A click on a sign is a container action (`src/kind.rs:37-38`), and vanilla opens an unwaxed sign for editing: the rules board could be changed. Every chest and pot of the spawn is open |
| B. Access for all, and Lootr containers | Doors, trapdoors, gates, buttons, levers, pressure plates, beds, bells, note blocks, jukeboxes, repeaters, redstone wire (`src/kind.rs:6-23`); blocks of the namespace `lootr:` with a block entity | A vanilla starter chest (no Lootr) stays closed; the owner wants it open (answer 2) |
| **B2. Access for all, and chests, barrels and Lootr containers** | As B, and also `minecraft:chest`, `minecraft:trapped_chest`, `minecraft:barrel` | Without Lootr the first player can take the loot of a chest; the owner accepts this (answer 2) |
| C. A public level per claim, set by the command | Any level | More command, more saved data, more to test; no user for it now |

**Choice: B2** (the owner's answers 1 and 2, 2026-12-04). It needs no saved data. Signs, flower pots, cakes, item
frames, armor stands, animals, the other containers (furnaces, hoppers, droppers, shulker boxes, ender chests...)
and all building stay closed to players without trust.

How:

- `Claim::trust_of(player)` (`src/claims/mod.rs:71-77`): in an admin claim, a player with no trust there has
  `Trust::Access`. A trusted player keeps their level. The server owner (0) is never a player.
- `kind::click(id, has_contents)` (`src/kind.rs:28-37`) stays. A new `kind::public_container(id)`: whether `id` is
  `minecraft:chest`, `minecraft:trapped_chest`, `minecraft:barrel`, or in the namespace `lootr:`. With Lootr, each
  player gets their own loot from such a block (`../horizon-lootr/src/container.rs:11-14`: `lootr:lootr_chest`,
  `lootr:lootr_trapped_chest`, `lootr:lootr_barrel`, `lootr:lootr_shulker`). A namespace test also takes a Lootr
  block that comes later. The copper chests of the game are not in the list: the owner named chests, trapped chests
  and barrels; they can be added in one line.
- `rules::click_action(claim, action, public)` gives the action after this rule: in an admin claim, a container
  click on a public container needs only `Action::Access`. The rule is in `src/claims/rules.rs` (a function without the game, tested in
  `src/claims/tests.rs`); `protect::refuse_click` (`src/game/protect.rs:62-78`) passes the block id to it.
- Lootr converts a loot chest when its chunk loads (`../horizon-lootr/src/convert.rs:1-7`), so a player clicks a
  `lootr:` block, not a `minecraft:chest`. Grief Protection's click hook runs at the priority 1000
  (`src/lib.rs:32-35`, `98-128`), before Lootr's (default 0, `../horizon-lootr/src/lib.rs:168`). When the claim
  allows the click, Lootr opens the player's own loot.

Not changed: hitting animals, using entities, buckets and fire need the same trust as before, so in an admin claim
only admins (and players trusted there) do them. `block_ignite` does not know admins (`src/game/outside.rs:31-33`;
README, "Limits of the Horizon hooks"): an admin who wants to light a fire in an admin claim trusts himself with
`/trust` first. This is the same limit as in a player's claim.

## D3. The command

| Option | Usage | For | Against |
|---|---|---|---|
| **A. `adminclaim create <from:column_pos> <to:column_pos> [dimension:dimension]`** | `adminclaim create 10 20 73 83 minecraft:overworld` | The same text as the Spawn plan's `adminclaim create <x1> <z1> <x2> <z2> [dimension]` (a `column_pos` is `x z`). A player can write `~-32 ~-32 ~32 ~32`. The engine resolves `~` and checks the dimension (`../horizon/crates/horizon-mod-vocab/src/command/mod.rs:101`, `107`; a dimension the world has not loaded is refused before the hook, `hooks/run_mod_command.rs:8-10`) | None found |
| B. Four `integer` arguments | Same text | | No `~` for a player in game |
| C. `adminclaim` at the player's place with a radius | `/adminclaim 32` | Short | The console has no place; the Spawn mod needs corners |

**Choice: A**, with `adminclaim list` (no arguments). Both are `Command::op(..., 2)`
(`../horizon/crates/horizon-mod-vocab/src/command/types.rs:54`). The code goes into a new file `src/game/admin.rs`,
because `src/game/commands.rs` is 371 lines. `commands::run` (`src/game/commands.rs:75-77`) sends `adminclaim` there,
for a player and for the console.

`create`:

1. The dimension: the argument; else the player's dimension; else (the console) `minecraft:overworld`.
2. If an admin claim of this dimension has exactly these corners: say "already there", change nothing. This makes a
   second run by the Spawn mod, or by a person, safe.
3. Else `Claims::add_admin(claim)`: refuse an overlap with any claim (the reply names the other claim's owner and
   corners); no claim blocks; no smallest size. A claim of one column is allowed: it is the admin's choice.
4. Say the result to the runner (the console gets English, `src/game/commands.rs:43-50`) and write one line to the
   server log (`game::log`, `src/game/mod.rs:104-106`): made, already there, or refused and why.

The Spawn mod runs the command with `run_command`, which has no output (`services.rs:176-190`), so the log line is
where a person sees the result.

## D4. The index and the resize

- `Claims::add` checks size, claim blocks and overlap (`src/claims/index.rs:141-175`). An admin claim needs only the
  overlap check. `Claims::add_admin` and a `Limits::none()` (no smallest size, no claim-block limit) do this without a
  second copy of `check`.
- The golden shovel already lets an admin resize every claim (`src/tool.rs:93`). `shovel::resize`
  (`src/game/shovel.rs:123-144`) takes the claim blocks of the owner; for an admin claim it uses `Limits::none()`,
  and the reply has no "claim blocks left" (that number means nothing for the server).
- `/abandonclaim` (`src/game/commands.rs:151-175`) already lets an admin remove any claim. For an admin claim the
  reply is "Admin claim removed" without claim blocks, and the log gets a line.

## D5. Messages

The messages that name an owner say "the claim of player {owner}" in ru and uk (`src/lang.rs:53-72`). "Player
Server" reads badly, so an admin claim has its own messages instead of a name:

| Key | Where | en |
|---|---|---|
| `ServerLand` | every refusal in an admin claim (also a body of Knockout) | This land belongs to the server. You cannot do this here. |
| `OwnedByServer` | the stick, a shovel click in an admin claim | This land belongs to the server. |
| `OverlapsServer` | a player's claim over an admin claim | This claim overlaps land of the server. |
| `TrustListServer` | `/trustlist` head | Admin claim: |
| `AdminClaimMade` | `create` | Admin claim {id} made in {dimension}: {x1} {z1} to {x2} {z2}, {area} blocks. |
| `AdminClaimThere` | `create`, the same corners | Admin claim {id} is there already. |
| `AdminClaimOverlaps` | `create`, refused | Not made: it overlaps claim {id} of {owner} ({x1} {z1} to {x2} {z2}). |
| `AdminClaimLine` | `list` | {id}: {dimension} {x1} {z1} to {x2} {z2}, {area} blocks |
| `AdminClaimNone` | `list` | There are no admin claims. |
| `AdminResized` | the shovel | Admin claim changed: {area} blocks. |
| `AdminRemoved` | `/abandonclaim` | Admin claim removed. |

Each in en, ru and uk, with the same places (the test `every_message_has_three_texts_with_the_same_places`,
`src/lang.rs:320`). `src/lang.rs` is 373 lines, so the `messages!` table moves to `src/lang/messages.rs`, and
`src/lang.rs` keeps the language, the styles and the tests. `protect::refused_saying`
(`src/game/protect.rs:17-35`) takes `ServerLand` when the claim is an admin claim. `name_of`
(`src/game/mod.rs:175-180`) does not change.

## D6. Checks

- Unit tests without the game (`src/claims/tests.rs`, `src/tests.rs`): an admin claim costs no claim blocks and has no
  smallest size; it refuses an overlap both ways; a player without trust has access in it, not container or build;
  a trusted player keeps their level; an admin may do everything; a chest, a trapped chest, a barrel and a `lootr:` block are
  open in an admin claim and not in a player's claim; a furnace and a sign stay closed in an admin claim; water crosses between two admin claims and stops at a player's claim; `claims.json` with an
  admin claim is saved and read back; the second `create` with the same corners changes nothing.
- In game, on a local dedicated server (`../horizon-work/`), with Lootr: the console runs `adminclaim create`;
  a non-operator opens a door, a gate, a button, a Lootr chest and a vanilla chest and barrel, and cannot break,
  place, open a furnace,
  edit a sign or hit a sheep; an operator builds; the stick and `/adminclaim list`; a restart keeps the claim; the
  console runs the same `create` again and nothing changes. Without the Spawn mod and without Lootr, Grief Protection
  starts and works as before.
- With the Spawn mod, when it is ready: a new world gets the admin claim once (the Spawn change checks it, its task
  7.2 and 7.3).
