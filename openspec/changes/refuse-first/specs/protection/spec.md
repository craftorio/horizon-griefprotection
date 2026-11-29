## ADDED Requirements

### Requirement: The claim decides before other mods

The hooks that refuse what a player does in a claim SHALL run before the hooks of mods at the default listener
priority. A refused action SHALL NOT reach those mods.

#### Scenario: Carry picks up a chest in a claim

- **WHEN** a player without container trust sneaks with empty hands and right-clicks a chest in a claim, and Carry
  is installed
- **THEN** the click is refused with the message of the claim, and the chest stays

#### Scenario: Carry picks up an animal in a claim

- **WHEN** a player without container trust sneaks with empty hands and right-clicks a pig in a claim
- **THEN** the click is refused with the message of the claim, and the pig stays

#### Scenario: A trusted player

- **WHEN** a player with container trust does the same
- **THEN** Carry picks the chest or the pig up
