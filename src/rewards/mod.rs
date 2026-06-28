use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RewardType {
    Stella,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reward {
    pub reward_type: RewardType,
    pub amount: u64,
    pub condition_trigger: String,
}

impl Reward {
    pub fn new(reward_type: RewardType, amount: u64, condition_trigger: impl Into<String>) -> Self {
        Self { reward_type, amount, condition_trigger: condition_trigger.into() }
    }
}

pub struct RewardManager {
    granted: std::collections::HashSet<String>,
    pub rewards: Vec<Reward>,
}

impl RewardManager {
    pub fn new() -> Self {
        Self { granted: std::collections::HashSet::new(), rewards: Vec::new() }
    }

    pub fn grant(&mut self, reward: Reward) -> bool {
        if self.granted.contains(&reward.condition_trigger) { return false; }
        self.granted.insert(reward.condition_trigger.clone());
        self.rewards.push(reward);
        true
    }

    pub fn grant_for_puzzle(&mut self, reward: Reward, puzzle_solved: bool) -> bool {
        if !puzzle_solved { return false; }
        self.grant(reward)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grant_reward_once() {
        let mut manager = RewardManager::new();
        let reward = Reward::new(RewardType::Stella, 10, "puzzle1");
        assert!(manager.grant(reward.clone()));
        assert_eq!(manager.rewards.len(), 1);
        assert!(!manager.grant(reward));
        assert_eq!(manager.rewards.len(), 1);
    }

    #[test]
    fn grant_only_when_solved() {
        let mut manager = RewardManager::new();
        let reward = Reward::new(RewardType::Stella, 10, "puzzle1");

        // When puzzle is not solved, reward should not be granted
        assert!(!manager.grant_for_puzzle(reward.clone(), false));
        assert_eq!(manager.rewards.len(), 0);

        // When puzzle is solved, reward should be granted
        assert!(manager.grant_for_puzzle(reward.clone(), true));
        assert_eq!(manager.rewards.len(), 1);

        // Duplicate prevention still works
        assert!(!manager.grant_for_puzzle(reward, true));
        assert_eq!(manager.rewards.len(), 1);
    }
}
