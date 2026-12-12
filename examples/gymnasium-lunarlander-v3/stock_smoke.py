"""Run the stock Farama and random development baselines, not Forge."""
from statistics import mean

import gymnasium as gym
from gymnasium.envs.box2d.lunar_lander import heuristic


def evaluate(use_heuristic):
    env = gym.make("LunarLander-v3", render_mode=None)
    returns = []
    try:
        for seed in range(20_000, 20_032):
            observation, _ = env.reset(seed=seed)
            env.action_space.seed(seed)
            total = 0.0
            while True:
                action = (
                    int(heuristic(env.unwrapped, observation))
                    if use_heuristic
                    else int(env.action_space.sample())
                )
                observation, reward, terminated, truncated, _ = env.step(action)
                total += float(reward)
                if terminated or truncated:
                    returns.append(total)
                    break
    finally:
        env.close()
    return mean(returns), sum(score >= 200 for score in returns)


if __name__ == "__main__":
    for label, use_heuristic in (("Farama stock", True), ("Random", False)):
        average, threshold_count = evaluate(use_heuristic)
        print(f"{label}: mean={average:.2f}; at least 200={threshold_count}/32")
