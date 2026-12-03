## ADDED Requirements

### Requirement: Admin claims belong to the server

An admin claim SHALL be a claim whose owner is the server, not a player. It SHALL cost no claim blocks and have no
smallest size. It SHALL NOT overlap another claim. It SHALL be saved in `claims.json` with the other claims, and the
file SHALL stay format version 2. Only admins SHALL make, change or remove an admin claim.

#### Scenario: No claim blocks
- **WHEN** an admin claim of 64 × 64 columns is made
- **THEN** no player's claim blocks change
- **AND** `/claimslist` of the admin who made it does not list it

#### Scenario: An overlap with a player's claim
- **WHEN** Alex has a claim from x 0 to 20 and z 0 to 20, and the console runs `adminclaim create 10 10 40 40`
- **THEN** no admin claim is made
- **AND** the reply and the server log name Alex's claim

#### Scenario: A player's claim over an admin claim
- **WHEN** Steve makes a claim that shares one column with an admin claim
- **THEN** the claim is not made
- **AND** Steve is told that the claim overlaps land of the server

#### Scenario: The admin claim stays after a restart
- **WHEN** an admin claim is made and the server restarts
- **THEN** the admin claim is in place, and `adminclaim list` shows it

#### Scenario: Not removed with a player's claims
- **WHEN** the admin who made an admin claim runs `/abandonallclaims` twice
- **THEN** the admin claim stays

#### Scenario: Removed by an admin
- **WHEN** an admin stands in an admin claim and runs `/abandonclaim`
- **THEN** the admin claim is removed
- **AND** the admin is told that the admin claim is removed, and the server log has a line

### Requirement: Make admin claims with a command

`/adminclaim create <from> <to> [dimension]` SHALL make an admin claim with the corner columns `from` and `to`, in
the given dimension, else the player's, else the overworld (the console). With the corners of an admin claim that
is there already, it SHALL change nothing. `/adminclaim list` SHALL show every admin claim. Both SHALL need
permission level 2. Each create SHALL write its result to the server log.

#### Scenario: The console makes an admin claim
- **WHEN** the console runs `adminclaim create -32 -32 31 31 minecraft:overworld`
- **THEN** an admin claim from x -32 to 31 and z -32 to 31 in the overworld is made
- **AND** the server log says so

#### Scenario: A second run
- **WHEN** the console runs the same `adminclaim create` line a second time
- **THEN** nothing changes
- **AND** the reply says that the admin claim is there already

#### Scenario: An admin in game
- **WHEN** an operator stands at x 100, z 200 in the nether and runs `/adminclaim create ~-5 ~-5 ~5 ~5`
- **THEN** an admin claim from x 95 to 105 and z 195 to 205 in the nether is made

#### Scenario: A player who is not an admin
- **WHEN** a player who is not an operator runs `/adminclaim list`
- **THEN** the command is refused as a command of a higher permission level

#### Scenario: Grief Protection alone
- **WHEN** the server has Grief Protection and neither the Craftorio Spawn mod nor Lootr
- **THEN** Grief Protection starts, and its claims and commands work as before
- **AND** `adminclaim` works from the console

### Requirement: Messages for land of the server

A message about an admin claim SHALL NOT name a player as its owner. The stick, a refusal, an overlap and
`/trustlist` SHALL say that the land belongs to the server, in the player's language (en, ru or uk).

#### Scenario: The stick on an admin claim
- **WHEN** a player whose game is in Russian clicks a block of an admin claim with a stick
- **THEN** the player sees its borders
- **AND** the player is told in Russian that the land belongs to the server
