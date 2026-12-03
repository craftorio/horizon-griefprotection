## ADDED Requirements

### Requirement: Every player has access trust in an admin claim

In an admin claim, every player SHALL have access trust (doors, gates, buttons and the other blocks of "Doors and
switches need access trust"), and nothing more unless an admin trusts them there. An admin SHALL do everything there.
A refusal SHALL say that the land belongs to the server.

#### Scenario: A door at the spawn
- **WHEN** Steve is not an operator and clicks a door in an admin claim
- **THEN** the door opens

#### Scenario: Building at the spawn
- **WHEN** Steve is not an operator and breaks or places a block in an admin claim
- **THEN** the block stays as it was
- **AND** Steve is told that the land belongs to the server

#### Scenario: A sign at the spawn
- **WHEN** Steve is not an operator and clicks a sign in an admin claim
- **THEN** the sign does not open for editing

#### Scenario: An operator builds
- **WHEN** an operator of level 2 breaks a block in an admin claim
- **THEN** the block breaks

#### Scenario: A trusted builder
- **WHEN** an admin stands in an admin claim and runs `/trust Steve`, and Steve breaks a block in it
- **THEN** the block breaks

### Requirement: Chests, barrels and Lootr containers open in an admin claim

In an admin claim, a click on a chest, a trapped chest or a barrel (`minecraft:chest`, `minecraft:trapped_chest`,
`minecraft:barrel`), or on a block of the namespace `lootr:` that holds something, SHALL need only access trust.
Every other block that holds something (a furnace, a hopper, a shulker box, a sign, a flower pot...) SHALL still
need container trust in an admin claim. In a player's claim, these chests, barrels and Lootr containers SHALL still
need container trust.

#### Scenario: The starter chest with Lootr
- **WHEN** the server has Lootr, and Steve is not an operator and clicks the `lootr:lootr_chest` in an admin claim
- **THEN** the chest opens, with Steve's own loot

#### Scenario: A vanilla chest at the spawn
- **WHEN** Steve is not an operator and clicks a `minecraft:chest` or a `minecraft:barrel` in an admin claim
- **THEN** it opens, and Steve can take what is in it

#### Scenario: A furnace at the spawn
- **WHEN** Steve is not an operator and clicks a `minecraft:furnace` in an admin claim
- **THEN** the furnace does not open
- **AND** Steve is told that the land belongs to the server

#### Scenario: A chest in a player's claim
- **WHEN** Steve has no trust in Alex's claim and clicks a `minecraft:chest` or a `lootr:lootr_chest` in it
- **THEN** the chest does not open

### Requirement: Nothing from outside changes an admin claim

An admin claim SHALL be protected from fluids, fire, pistons, dispensers, explosions and mobs as every claim. Two admin
claims have one owner, so a fluid or a piston SHALL work between them as between two claims of one player.

#### Scenario: Water from a player's claim
- **WHEN** water flows from Alex's claim toward an admin claim next to it
- **THEN** the water stops at the border of the admin claim

#### Scenario: Water between two admin claims
- **WHEN** water flows from one admin claim into another admin claim
- **THEN** the water flows as in vanilla
