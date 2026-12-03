## ADDED Requirements

### Requirement: Change the size of an admin claim with the golden shovel

An admin SHALL resize an admin claim with the golden shovel, as the owner resizes a player's claim. The changed
admin claim SHALL need no claim blocks and have no smallest size, and SHALL NOT overlap another claim. A player who is
not an admin SHALL NOT start a resize of an admin claim.

#### Scenario: An admin makes the spawn claim larger
- **WHEN** an operator clicks the corner (31, 31) of an admin claim from (-32, -32) to (31, 31) with the golden
  shovel, and then clicks (40, 40)
- **THEN** the admin claim goes from (-32, -32) to (40, 40)
- **AND** the operator is told the new area, with no claim blocks

#### Scenario: A player clicks a corner of an admin claim
- **WHEN** Steve is not an operator and clicks a corner of an admin claim with the golden shovel
- **THEN** no resize starts
- **AND** Steve sees its borders and is told that the land belongs to the server
