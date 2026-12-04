//! Admin claims: land of the server.

use super::index::{Claims, Limits, Refusal};
use super::rules::{Action, allowed, click_action};
use super::{SERVER, Trust, rectangle};
use crate::kind::{click, public_container, punch_container};
use crate::outside::may_cross;

const ALEX: u128 = 1;
const STEVE: u128 = 2;
const WORLD: &str = "minecraft:overworld";

/// An admin claim from -32 -32 to 31 31; Alex owns x 40 to 50, z 0 to 10.
fn claims() -> (Claims, u64, u64) {
    let mut claims = Claims::default();
    let spawn = claims
        .add_admin(rectangle(0, ALEX, WORLD, [-32, -32], [31, 31], 0))
        .unwrap();
    let alex = claims
        .add(rectangle(0, ALEX, WORLD, [40, 0], [50, 10], 0), 1000, 5, 100)
        .unwrap();
    (claims, spawn, alex)
}

#[test]
fn an_admin_claim_belongs_to_the_server_and_costs_no_claim_blocks() {
    let (claims, spawn, alex) = claims();
    let claim = claims.get(spawn).unwrap();
    assert!(claim.is_admin() && claim.owner == SERVER);
    assert!(!claims.get(alex).unwrap().is_admin());
    assert_eq!(claims.used_by(ALEX), 121, "only Alex's own claim");
    assert_eq!(claims.of_owner(ALEX).len(), 1);
    assert_eq!(claims.admin_claims().len(), 1);
}

#[test]
fn an_admin_claim_has_no_smallest_size() {
    let mut claims = Claims::default();
    let id = claims.add_admin(rectangle(0, 0, WORLD, [5, 5], [5, 5], 0)).unwrap();
    assert_eq!(claims.get(id).map(|c| c.area()), Some(1));
}

#[test]
fn an_admin_claim_and_a_players_claim_do_not_overlap() {
    let (mut claims, spawn, alex) = claims();
    assert_eq!(
        claims.add_admin(rectangle(0, 0, WORLD, [45, 5], [60, 60], 0)),
        Err(Refusal::Overlaps(alex))
    );
    assert_eq!(
        claims.add(rectangle(0, STEVE, WORLD, [31, 31], [36, 50], 0), 1000, 5, 1),
        Err(Refusal::Overlaps(spawn))
    );
    assert!(
        claims
            .add_admin(rectangle(0, 0, "minecraft:the_nether", [0, 0], [9, 9], 0))
            .is_ok()
    );
}

#[test]
fn the_admin_claim_with_the_same_corners_is_found() {
    let (claims, spawn, _) = claims();
    let found = |dimension, a, b| claims.admin_claim_at(dimension, a, b).map(|c| c.id);
    assert_eq!(found(WORLD, [31, 31], [-32, -32]), Some(spawn), "any two corners");
    assert_eq!(found(WORLD, [-32, -32], [30, 31]), None);
    assert_eq!(found("minecraft:the_nether", [-32, -32], [31, 31]), None);
    assert_eq!(found(WORLD, [40, 0], [50, 10]), None, "a player's claim");
}

#[test]
fn an_admin_resizes_an_admin_claim_without_limits() {
    let (mut claims, spawn, alex) = claims();
    assert_eq!(claims.resize(spawn, [-32, -32], [39, 39], Limits::none()), Ok(()));
    assert_eq!(claims.get(spawn).map(|c| c.max), Some([39, 39]));
    assert_eq!(
        claims.resize(spawn, [-32, -32], [40, 40], Limits::none()),
        Err(Refusal::Overlaps(alex))
    );
    assert_eq!(claims.resize(spawn, [0, 0], [0, 0], Limits::none()), Ok(()));
}

#[test]
fn every_player_has_access_in_an_admin_claim_and_nothing_more() {
    let (mut claims, spawn, _) = claims();
    let claim = claims.get_mut(spawn).unwrap();
    claim.trusted.insert(STEVE, Trust::Build);
    let claim = claims.get(spawn).unwrap();
    assert_eq!(claim.trust_of(ALEX), Some(Trust::Access));
    assert_eq!(
        claim.trust_of(STEVE),
        Some(Trust::Build),
        "a trusted player keeps the level"
    );
    assert!(allowed(claim, ALEX, Action::Access, false).is_ok());
    for action in [Action::Container, Action::Build, Action::Manage] {
        assert!(allowed(claim, ALEX, action, false).is_err(), "{action:?}");
        assert!(allowed(claim, ALEX, action, true).is_ok(), "an admin: {action:?}");
    }
    assert!(allowed(claim, STEVE, Action::Build, false).is_ok());
    assert_eq!(allowed(claim, ALEX, Action::Build, false).unwrap_err().owner, SERVER);
}

#[test]
fn chests_barrels_and_lootr_containers_open_only_in_an_admin_claim() {
    let (claims, spawn, alex) = claims();
    let spawn = claims.get(spawn).unwrap();
    let alex = claims.get(alex).unwrap();
    let may_open = |claim, id: &str, contents| {
        let action = click(id, contents).unwrap();
        allowed(claim, STEVE, click_action(claim, action, public_container(id)), false).is_ok()
    };
    for id in [
        "minecraft:chest",
        "minecraft:trapped_chest",
        "minecraft:barrel",
        "lootr:lootr_chest",
        "lootr:lootr_shulker",
        "craftorio_barrels:iron_barrel",
    ] {
        assert!(may_open(spawn, id, true), "{id} in an admin claim");
        assert!(!may_open(alex, id, true), "{id} in a player's claim");
    }
    for (id, contents) in [
        ("minecraft:furnace", true),
        ("minecraft:oak_sign", true),
        ("minecraft:shulker_box", true),
        ("minecraft:ender_chest", true),
        ("minecraft:hopper", true),
        ("minecraft:flower_pot", false),
        ("minecraft:potted_poppy", false),
        ("minecraft:cake", false),
    ] {
        assert!(!may_open(spawn, id, contents), "{id} in an admin claim");
    }
    assert!(may_open(spawn, "minecraft:oak_door", false));
    assert_eq!(click_action(spawn, Action::Build, true), Action::Build);
}

#[test]
fn water_flows_between_admin_claims_and_stops_at_a_players_claim() {
    let (mut claims, _, _) = claims();
    claims
        .add_admin(rectangle(0, 0, WORLD, [32, -32], [35, -20], 0))
        .unwrap();
    assert!(may_cross(&claims, WORLD, [31, -25], [32, -25]), "admin to admin");
    assert!(!may_cross(&claims, WORLD, [-33, 0], [-32, 0]), "unclaimed to admin");
    assert!(!may_cross(&claims, WORLD, [40, 5], [31, 5]), "Alex to admin");
    assert!(!may_cross(&claims, WORLD, [31, 5], [40, 5]), "admin to Alex");
}

#[test]
fn an_admin_claim_is_saved_and_read_back_as_version_2() {
    let (claims, spawn, _) = claims();
    let text = crate::store::to_text(&claims);
    assert!(text.contains("\"version\": 2"));
    let read = crate::store::from_text(&text).unwrap();
    assert_eq!(read.list(), claims.list());
    assert!(read.get(spawn).unwrap().is_admin());
}

#[test]
fn a_second_create_with_the_same_corners_changes_nothing() {
    use crate::game::admin::{Made, make};
    let (mut claims, spawn, alex) = claims();
    assert_eq!(make(&mut claims, WORLD, [31, 31], [-32, -32]), Made::There(spawn));
    let before = claims.list();
    assert_eq!(make(&mut claims, WORLD, [-32, -32], [31, 31]), Made::There(spawn));
    assert_eq!(claims.list(), before);
    let Made::Overlaps(other) = make(&mut claims, WORLD, [45, 5], [60, 60]) else {
        panic!("an overlap with Alex's claim");
    };
    assert_eq!(other.id, alex);
    let Made::New(new) = make(&mut claims, "minecraft:the_nether", [-5, -5], [5, 5]) else {
        panic!("a new admin claim");
    };
    assert!(new.is_admin() && claims.get(new.id).is_some());
}

#[test]
fn a_punch_takes_items_only_from_a_barrel_of_craftorio_barrels() {
    assert!(punch_container("craftorio_barrels:diamond_barrel"));
    assert!(!punch_container("minecraft:barrel"));
    assert!(!punch_container("minecraft:chest"));
}

#[test]
fn every_player_uses_an_idol() {
    use crate::claims::rules::Action;
    for id in ["craftorio_idols:idol", "craftorio_idols:global_idol"] {
        assert_eq!(click(id, true), None, "{id}");
    }
    assert_eq!(click("minecraft:chest", true), Some(Action::Container));
}

#[test]
fn other_mods_read_who_owns_the_land() {
    use crate::game::admin::owner_line;
    let claim = |owner| rectangle(1, owner, "minecraft:overworld", [0, 0], [9, 9], 0);
    assert_eq!(owner_line(None), "claim owner: none");
    assert_eq!(owner_line(Some(&claim(SERVER))), "claim owner: server");
    let steve = claim(0xdd82_3a0c_b94a_369f_acd6_ddd2_87e3_180e);
    assert_eq!(
        owner_line(Some(&steve)),
        "claim owner: dd823a0c-b94a-369f-acd6-ddd287e3180e"
    );
}
