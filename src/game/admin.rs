//! `/adminclaim`: admin claims, land of the server, for admins and the console. The Craftorio Spawn mod runs
//! `adminclaim create` from the console when it builds the spawn.

use super::commands::Runner;
use super::{log, name_of, with};
use crate::claims::index::Refusal;
use crate::claims::{Claim, SERVER, rectangle};
use crate::lang::{Key, Lang, say};
use mod_api::{Command, CommandArgumentValue, CommandInvocation, ConsoleLevel, DimensionKey, ServerHost, Text};
use std::fmt::Display;

/// The usages of `/adminclaim`: permission level 2, as `/adjustbonusclaimblocks`.
pub fn usages() -> Vec<Command> {
    vec![
        Command::op(
            "adminclaim create <from:column_pos> <to:column_pos> [dimension:dimension]",
            2,
        ),
        Command::op("adminclaim list", 2),
        Command::op("adminclaim owner <at:column_pos> [dimension:dimension]", 2),
    ]
}

/// The answer of `/adminclaim owner`, for other mods: the same line for every player and the console.
pub fn owner_line(claim: Option<&Claim>) -> String {
    let owner = match claim {
        None => "none".to_owned(),
        Some(claim) if claim.is_admin() => "server".to_owned(),
        Some(claim) => {
            let hex = format!("{:032x}", claim.owner);
            let parts = [&hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..]];
            parts.join("-")
        }
    };
    format!("claim owner: {owner}")
}

/// What `create` did.
#[derive(Clone, Debug, PartialEq)]
pub enum Made {
    /// A new admin claim.
    New(Claim),
    /// An admin claim with these corners was there already.
    There(u64),
    /// The claim overlaps this other claim.
    Overlaps(Claim),
}

/// Runs `/adminclaim create`, `/adminclaim list` or `/adminclaim owner`.
pub fn run(host: &mut dyn ServerHost, runner: Runner, command: &CommandInvocation) {
    let column = |name: &str| match command.argument(name) {
        Some(CommandArgumentValue::ColumnPos(pos)) => Some(*pos),
        _ => None,
    };
    let dimension = match command.argument("dimension") {
        Some(CommandArgumentValue::Dimension(level)) => level.dimension(),
        _ => command.dimension,
    };
    match command.literals.get(1).map(String::as_str) {
        Some("create") => {
            let (Some(from), Some(to)) = (column("from"), column("to")) else {
                return;
            };
            let dimension = dimension_name(host, dimension);
            create(host, runner, &dimension, from, to);
        }
        Some("list") => list(host, runner),
        Some("owner") => {
            let Some([x, z]) = column("at") else { return };
            let dimension = dimension_name(host, dimension);
            let line = with(|state| owner_line(state.claims(host).at(&dimension, x, z)));
            let _ = host.commands().feedback(Text::literal(line));
        }
        _ => {}
    }
}

/// The name of the dimension `key`: `minecraft:overworld`.
fn dimension_name(host: &dyn ServerHost, key: DimensionKey) -> String {
    key.id(host).unwrap_or_else(|| "minecraft:overworld".to_owned())
}

/// Makes the admin claim with the corners `a` and `b` in `dimension`, without the game.
pub fn make(claims: &mut crate::claims::index::Claims, dimension: &str, a: [i32; 2], b: [i32; 2]) -> Made {
    if let Some(there) = claims.admin_claim_at(dimension, a, b) {
        return Made::There(there.id);
    }
    let claim = rectangle(0, SERVER, dimension, a, b, 0);
    match claims.add_admin(claim.clone()) {
        Ok(id) => Made::New(Claim { id, ..claim }),
        Err(Refusal::Overlaps(other)) => match claims.get(other) {
            Some(other) => Made::Overlaps(other.clone()),
            None => Made::There(other),
        },
        // an admin claim has no size or claim-block limits
        Err(_) => Made::There(0),
    }
}

fn create(host: &mut dyn ServerHost, runner: Runner, dimension: &str, a: [i32; 2], b: [i32; 2]) {
    let made = with(|state| {
        let made = make(state.claims(host), dimension, a, b);
        if matches!(made, Made::New(_)) {
            state.changed();
        }
        made
    });
    match made {
        Made::New(claim) => {
            let area = claim.area();
            let values: [(&str, &dyn Display); 7] = [
                ("id", &claim.id),
                ("dimension", &claim.dimension),
                ("x1", &claim.min[0]),
                ("z1", &claim.min[1]),
                ("x2", &claim.max[0]),
                ("z2", &claim.max[1]),
                ("area", &area),
            ];
            report(host, runner, ConsoleLevel::Info, Key::AdminClaimMade, &values);
        }
        Made::There(id) => report(host, runner, ConsoleLevel::Info, Key::AdminClaimThere, &[("id", &id)]),
        Made::Overlaps(other) => {
            let owner = if other.is_admin() {
                "server".to_owned()
            } else {
                name_of(host, other.owner)
            };
            let values: [(&str, &dyn Display); 6] = [
                ("id", &other.id),
                ("owner", &owner),
                ("x1", &other.min[0]),
                ("z1", &other.min[1]),
                ("x2", &other.max[0]),
                ("z2", &other.max[1]),
            ];
            report(host, runner, ConsoleLevel::Warn, Key::AdminClaimOverlaps, &values);
        }
    }
}

/// Says `key` to the runner, and writes it in English to the server log.
fn report(host: &mut dyn ServerHost, runner: Runner, level: ConsoleLevel, key: Key, values: &[(&str, &dyn Display)]) {
    runner.say(host, key, values);
    log(host, level, &format!("adminclaim: {}", say(Lang::En, key, values)));
}

/// Writes the removal of admin claim `claim` by `player` to the server log.
pub fn log_removed(host: &mut dyn ServerHost, player: u128, claim: &Claim) {
    let name = name_of(host, player);
    let line = format!(
        "adminclaim: {name} removed admin claim {} in {}: {} {} to {} {}",
        claim.id, claim.dimension, claim.min[0], claim.min[1], claim.max[0], claim.max[1]
    );
    log(host, ConsoleLevel::Info, &line);
}

fn list(host: &mut dyn ServerHost, runner: Runner) {
    let claims: Vec<Claim> = with(|state| state.claims(host).admin_claims().into_iter().cloned().collect());
    if claims.is_empty() {
        runner.say(host, Key::AdminClaimNone, &[]);
    }
    for claim in claims {
        let area = claim.area();
        let values: [(&str, &dyn Display); 7] = [
            ("id", &claim.id),
            ("dimension", &claim.dimension),
            ("x1", &claim.min[0]),
            ("z1", &claim.min[1]),
            ("x2", &claim.max[0]),
            ("z2", &claim.max[1]),
            ("area", &area),
        ];
        runner.say(host, Key::AdminClaimLine, &values);
    }
}
