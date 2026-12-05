//! Decisions on small hand-made positions: a 7 x 1 strip of plains where player 1 has one unit to move.
use super::*;
use arena_bot::Player;

const PLAIN: u16 = 1;
const NEUTRAL_CITY: u16 = 34;
const BLUE_MOON_HQ: u16 = 47;

fn player(id: u32) -> Player {
    Player { id, funds: 0, meter: 0, order: id as u8, eliminated: false, power: 0 }
}

fn unit(id: u32, owner: u32, unit_type: u8, x: u8) -> Unit {
    Unit { id, owner, unit_type, x, y: 0, hp: 10, ammo: AMMO[unit_type as usize], fuel: 99, flags: 0 }
}

/// Unit 1 (player 1's, at x = 3) may wait one tile left or one tile right.
fn moves(unit_type: u8) -> Vec<Legal> {
    [2u8, 4].iter().map(|&x| Legal {
        kind: KIND_MOVE, then: WAIT, unit_type, path_len: 2, unit: 1, from: Some((3, 0)), to: Some((x, 0)), target: None, cargo: 0,
    }).collect()
}

/// Player 1 decides, with three players on these teams (player id, team).
fn decide_with(teams: &[(u32, u8)], terrain: Vec<u16>, buildings: Vec<Building>, units: Vec<Unit>) -> Option<(u8, u8)> {
    let legal = moves(units[0].unit_type);
    let game = Game { width: 7, height: 1, day: 1, current: 1, players: vec![player(1), player(2), player(3)] };
    let i = decide(1, Inputs { legal: legal.clone(), game, teams: teams.to_vec(), terrain, buildings, units });
    legal.get(i as usize).and_then(|a| a.to)
}

/// Player 2's HQ at x = 0 and a neutral city at x = 6; player 1's Infantry between them, nearer the HQ.
fn infantry_between_hq_and_city(teams: &[(u32, u8)]) -> Option<(u8, u8)> {
    let mut terrain = vec![PLAIN; 7];
    terrain[0] = BLUE_MOON_HQ;
    terrain[6] = NEUTRAL_CITY;
    let buildings = vec![Building { x: 0, y: 0, terrain: BLUE_MOON_HQ, owner: 2 }, Building { x: 6, y: 0, terrain: NEUTRAL_CITY, owner: 0 }];
    decide_with(teams, terrain, buildings, vec![unit(1, 1, U_INFANTRY, 3)])
}

/// Player 1's Tank at x = 3, a player 2 Tank at x = 1 and a player 3 Tank at x = 6.
fn tank_between_two_players(teams: &[(u32, u8)]) -> Option<(u8, u8)> {
    let units = vec![unit(1, 1, U_TANK, 3), unit(2, 2, U_TANK, 1), unit(3, 3, U_TANK, 6)];
    decide_with(teams, vec![PLAIN; 7], vec![], units)
}

const TEAMS: [(u32, u8); 3] = [(1, 0), (2, 0), (3, 1)]; // players 1 and 2 against 3
const FREE_FOR_ALL: [(u32, u8); 3] = [(1, 0), (2, 1), (3, 2)];
const NO_TEAM_INFO: [(u32, u8); 3] = [(1, 0), (2, 0), (3, 0)]; // a host from before teams

#[test]
fn infantry_leaves_a_teammates_hq_alone() {
    assert_eq!(infantry_between_hq_and_city(&TEAMS), Some((4, 0)));
}

#[test]
fn infantry_still_goes_for_an_opponents_hq_without_teams() {
    assert_eq!(infantry_between_hq_and_city(&FREE_FOR_ALL), Some((2, 0)));
    assert_eq!(infantry_between_hq_and_city(&NO_TEAM_INFO), Some((2, 0)));
}

#[test]
fn units_head_for_enemies_not_teammates() {
    assert_eq!(tank_between_two_players(&TEAMS), Some((4, 0)));
}

#[test]
fn units_head_for_the_nearest_opponent_without_teams() {
    assert_eq!(tank_between_two_players(&FREE_FOR_ALL), Some((2, 0)));
    assert_eq!(tank_between_two_players(&NO_TEAM_INFO), Some((2, 0)));
}

#[test]
fn teams_come_from_the_last_byte_of_each_player_in_game() {
    let mut b = vec![0u8; 16];
    b[12] = 2; // two players
    for (id, team) in [(7u32, 1u8), (9, 0)] {
        let mut r = [0u8; 16];
        r[..4].copy_from_slice(&id.to_le_bytes());
        r[15] = team;
        b.extend_from_slice(&r);
    }
    assert_eq!(teams(&b), vec![(7, 1), (9, 0)]);
    assert_eq!(teams(&[]), vec![]);
}

#[test]
fn allies_share_a_team_and_no_team_info_means_every_player_alone() {
    assert!(allied(&TEAMS, 1, 2));
    assert!(!allied(&TEAMS, 1, 3));
    assert!(!allied(&TEAMS, 1, 0)); // neutral
    assert!(!allied(&NO_TEAM_INFO, 1, 2));
    assert!(!allied(&FREE_FOR_ALL, 1, 2));
    assert!(allied(&NO_TEAM_INFO, 2, 2));
}
