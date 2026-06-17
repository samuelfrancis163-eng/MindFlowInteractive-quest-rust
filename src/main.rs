mod leaderboard;
mod rewards;
mod player;

use crate::rewards::{RewardManager, Reward, RewardType};

fn main() {
    let mut player = player::Player::new("player-1");
    player.add_score(100);
    let puzzle_index = player.advance_puzzle();
    // Initialize reward manager and grant reward for puzzle solve
    let mut reward_manager = RewardManager::new();
    let reward = Reward::new(RewardType::Stella, 10, format!("puzzle{}", puzzle_index));
    if reward_manager.grant(reward) {
        println!("Reward granted for solving puzzle {}", puzzle_index);
    } else {
        println!("Reward already granted for puzzle {}", puzzle_index);
    }
    player.add_item("compass");

    match player.to_json() {
        Ok(json) => println!("Player state: {json}"),
        Err(e) => eprintln!("Failed to serialize player: {e}"),
    }
}
