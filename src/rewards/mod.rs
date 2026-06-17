use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RewardType {
    Stella,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reward {
    pub reward_type: RewardType,
    pub amount: u64,
    pub trigger: String,
}

impl Reward {
    pub fn new(reward_type: RewardType, amount: u64, trigger: impl Into<String>) -> Self {
        Self { reward_type, amount, trigger: trigger.into() }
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
        if self.granted.contains(&reward.trigger) { return false; }
        self.granted.insert(reward.trigger.clone());
        self.rewards.push(reward);
        true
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
}
