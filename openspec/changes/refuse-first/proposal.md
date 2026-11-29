# Grief Protection: the claim refuses before other mods hear the action

## Why

On 2026-11-29 a player without trust picked up a chest with Carry (`craftorio/horizon-carry`) in another player's
claim. Mods of the same listener priority run in installation order, and Carry (`craftorio_carry`) comes before
`grief_protection`. Carry cancels the right click when it picks the chest up, so the hooks of this mod did not run
and the claim was never asked.

## What changes

- The hooks that refuse what a player does in a claim run at the listener priority 1000 (`#[listener(priority)]`):
  `break_block`, `entity_place`, `right_click_block`, `attack_entity`, `entity_interact`, `entity_interact_specific`,
  `bucket_empty`, `fill_bucket`. Mods at the default priority (0) hear the action only when the claim allows it.
- So a Carry pick-up of a block with contents needs container trust (the click on a container), and a Carry pick-up
  of a mob needs the trust that a use of that mob needs.
- Carry itself asks the game's break path before it takes a block without contents and before it leaves a block it
  puts down (Carry 0.6.1). This mod refuses that break without build trust, as every break.
- The version 0.3.1.

## Non-goals

- No rule that knows Carry. The claim sees Carry's actions only as clicks and breaks.
- No change of the trust levels.
