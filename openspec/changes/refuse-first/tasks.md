## 1. The order of the hooks

- [x] 1.1 `src/lib.rs`: `#[listener(priority = FIRST)]` (1000) on every hook that refuses what a player does.
- [x] 1.2 The version 0.3.1 in `Cargo.toml` and `horizon-mod.toml`.

## 2. Checks

- [x] 2.1 `make check`. `openspec validate --strict`.
- [x] 2.2 In game, on a local dedicated server with Carry 0.6.1: a claim of Host. Guest without trust cannot pick up
  the chest, the log or the pig, and cannot put a block down on the floor or into the water of the claim. With
  container trust Guest picks up the chest and the pig, but not the log, and cannot put down. With build trust
  everything works. Outside the claim everything works. Screenshots in
  `../horizon-work/screenshots/23-carry-claims/`.
- [ ] 2.3 Ship as a tag `v0.3.1`, together with Carry 0.6.1.
