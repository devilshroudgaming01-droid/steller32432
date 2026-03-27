#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Address, Env, String, Symbol, Vec,
};

// ─── Storage Keys ────────────────────────────────────────────────────────────

const ADMIN: Symbol       = symbol_short!("ADMIN");
const PLAYERS: Symbol     = symbol_short!("PLAYERS");
const MAX_ENTRIES: Symbol = symbol_short!("MAX_ENT");

// ─── Data Types ──────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayerEntry {
    pub player:    Address,
    pub username:  String,
    pub score:     u64,
    pub timestamp: u64,
}

// ─── Contract ────────────────────────────────────────────────────────────────

#[contract]
pub struct LeaderboardContract;

#[contractimpl]
impl LeaderboardContract {

    // ── Initialize ───────────────────────────────────────────────────────────

    pub fn initialize(env: Env, admin: Address, max_entries: u32) {
        if env.storage().instance().has(&ADMIN) {
            panic!("already initialized");
        }
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&MAX_ENTRIES, &max_entries);
        env.storage().instance().set(&PLAYERS, &Vec::<PlayerEntry>::new(&env));
    }

    // ── Private Helpers ──────────────────────────────────────────────────────

    fn load_admin(env: &Env) -> Address {
        env.storage().instance().get(&ADMIN).unwrap()
    }

    fn require_admin(env: &Env) {
        Self::load_admin(env).require_auth();
    }

    fn lowest_score(players: &Vec<PlayerEntry>) -> u64 {
        if players.is_empty() {
            return 0;
        }
        players.get(players.len() - 1).unwrap().score
    }

    fn sort_desc(env: &Env, mut players: Vec<PlayerEntry>) -> Vec<PlayerEntry> {
        let len = players.len() as usize;
        for i in 0..len {
            for j in 0..len.saturating_sub(1).saturating_sub(i) {
                let a = players.get(j as u32).unwrap();
                let b = players.get((j + 1) as u32).unwrap();
                if a.score < b.score {
                    players.set(j as u32, b.clone());
                    players.set((j + 1) as u32, a.clone());
                }
            }
        }
        players
    }

    // ── Score Submission ─────────────────────────────────────────────────────

    pub fn submit_score(env: Env, player: Address, username: String, score: u64) {
        player.require_auth();

        let max: u32 = env.storage().instance().get(&MAX_ENTRIES).unwrap_or(100);
        let mut players: Vec<PlayerEntry> =
            env.storage().instance().get(&PLAYERS).unwrap_or(Vec::new(&env));

        let timestamp = env.ledger().timestamp();
        let mut updated = false;

        // Update existing entry if score is higher
        for i in 0..players.len() {
            let mut entry = players.get(i).unwrap();
            if entry.player == player {
                if score > entry.score {
                    entry.score     = score;
                    entry.username  = username.clone();
                    entry.timestamp = timestamp;
                    players.set(i, entry);
                    updated = true;
                    env.events().publish(
                        (symbol_short!("LEADERBD"), symbol_short!("UPDATED")),
                        (player.clone(), score),
                    );
                }
                break;
            }
        }

        // New player
        if !updated {
            if (players.len() as u32) < max || score > Self::lowest_score(&players) {
                players.push_back(PlayerEntry { player: player.clone(), username, score, timestamp });
                players = Self::sort_desc(&env, players);
                while players.len() as u32 > max {
                    players.pop_back();
                }
                env.events().publish(
                    (symbol_short!("LEADERBD"), symbol_short!("ADDED")),
                    (player.clone(), score),
                );
            }
        } else {
            players = Self::sort_desc(&env, players);
        }

        env.storage().instance().set(&PLAYERS, &players);
    }

    // ── Read Functions ───────────────────────────────────────────────────────

    pub fn get_leaderboard(env: Env) -> Vec<PlayerEntry> {
        env.storage().instance().get(&PLAYERS).unwrap_or(Vec::new(&env))
    }

    pub fn get_top(env: Env, n: u32) -> Vec<PlayerEntry> {
        let players: Vec<PlayerEntry> =
            env.storage().instance().get(&PLAYERS).unwrap_or(Vec::new(&env));
        let limit = n.min(players.len()) as usize;
        let mut top = Vec::new(&env);
        for i in 0..limit {
            top.push_back(players.get(i as u32).unwrap());
        }
        top
    }

    pub fn get_player(env: Env, player: Address) -> Option<PlayerEntry> {
        let players: Vec<PlayerEntry> =
            env.storage().instance().get(&PLAYERS).unwrap_or(Vec::new(&env));
        for i in 0..players.len() {
            let entry = players.get(i).unwrap();
            if entry.player == player {
                return Some(entry);
            }
        }
        None
    }

    pub fn get_rank(env: Env, player: Address) -> u32 {
        let players: Vec<PlayerEntry> =
            env.storage().instance().get(&PLAYERS).unwrap_or(Vec::new(&env));
        for i in 0..players.len() {
            if players.get(i).unwrap().player == player {
                return i + 1;
            }
        }
        0
    }

    pub fn get_count(env: Env) -> u32 {
        let players: Vec<PlayerEntry> =
            env.storage().instance().get(&PLAYERS).unwrap_or(Vec::new(&env));
        players.len()
    }

    pub fn get_admin(env: Env) -> Address {
        env.storage().instance().get(&ADMIN).unwrap()
    }

    // ── Admin Functions ──────────────────────────────────────────────────────

    pub fn remove_player(env: Env, player: Address) {
        Self::require_admin(&env);
        let players: Vec<PlayerEntry> =
            env.storage().instance().get(&PLAYERS).unwrap_or(Vec::new(&env));
        let mut new_players = Vec::new(&env);
        for i in 0..players.len() {
            let entry = players.get(i).unwrap();
            if entry.player != player {
                new_players.push_back(entry);
            }
        }
        env.storage().instance().set(&PLAYERS, &new_players);
    }

    pub fn reset_leaderboard(env: Env) {
        Self::require_admin(&env);
        env.storage().instance().set(&PLAYERS, &Vec::<PlayerEntry>::new(&env));
        env.events().publish(
            (symbol_short!("LEADERBD"), symbol_short!("RESET")),
            (),
        );
    }

    pub fn set_admin(env: Env, new_admin: Address) {
        Self::require_admin(&env);
        env.storage().instance().set(&ADMIN, &new_admin);
        env.events().publish(
            (symbol_short!("LEADERBD"), symbol_short!("ADMIN")),
            new_admin,
        );
    }

    pub fn set_max_entries(env: Env, max: u32) {
        Self::require_admin(&env);
        env.storage().instance().set(&MAX_ENTRIES, &max);
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn setup() -> (Env, LeaderboardContractClient<'static>, Address) {
        let env    = Env::default();
        env.mock_all_auths();
        let id     = env.register_contract(None, LeaderboardContract);
        let client = LeaderboardContractClient::new(&env, &id);
        let admin  = Address::generate(&env);
        client.initialize(&admin, &10);
        (env, client, admin)
    }

    #[test]
    fn test_submit_and_rank() {
        let (env, client, _admin) = setup();
        let alice = Address::generate(&env);
        let bob   = Address::generate(&env);
        client.submit_score(&alice, &String::from_str(&env, "Alice"), &500);
        client.submit_score(&bob,   &String::from_str(&env, "Bob"),   &800);
        assert_eq!(client.get_rank(&bob),   1);
        assert_eq!(client.get_rank(&alice), 2);
        assert_eq!(client.get_count(),      2);
    }

    #[test]
    fn test_personal_best_only() {
        let (env, client, _admin) = setup();
        let alice = Address::generate(&env);
        client.submit_score(&alice, &String::from_str(&env, "Alice"), &500);
        client.submit_score(&alice, &String::from_str(&env, "Alice"), &300); // ignored
        client.submit_score(&alice, &String::from_str(&env, "Alice"), &700); // accepted
        assert_eq!(client.get_player(&alice).unwrap().score, 700);
    }

    #[test]
    fn test_top_n() {
        let (env, client, _admin) = setup();
        for i in 0..5u64 {
            let p = Address::generate(&env);
            client.submit_score(&p, &String::from_str(&env, "Player"), &(i * 100));
        }
        assert_eq!(client.get_top(&3).len(), 3);
    }

    #[test]
    fn test_reset() {
        let (env, client, _admin) = setup();
        let p = Address::generate(&env);
        client.submit_score(&p, &String::from_str(&env, "P"), &999);
        assert_eq!(client.get_count(), 1);
        client.reset_leaderboard();
        assert_eq!(client.get_count(), 0);
    }

    #[test]
    fn test_remove_player() {
        let (env, client, _admin) = setup();
        let alice = Address::generate(&env);
        let bob   = Address::generate(&env);
        client.submit_score(&alice, &String::from_str(&env, "Alice"), &500);
        client.submit_score(&bob,   &String::from_str(&env, "Bob"),   &800);
        client.remove_player(&alice);
        assert_eq!(client.get_count(), 1);
        assert!(client.get_player(&alice).is_none());
    }
}