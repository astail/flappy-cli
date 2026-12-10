//! headless モード: TTY 不要・端末ガード非経由で、決定論 autopilot + 固定 DT により
//! N フレーム自動実行し最終スコアを返す。CI のスモークテスト用。

use flappy_core::{autopilot_should_flap, Config, Game};

/// デフォルト Config で `seed` から `frames` フレーム autopilot 実行し最終スコアを返す。
/// 各フレームは core 共有コントローラ [`autopilot_should_flap`] の判断 → 固定 DT の `tick()`
/// （#160: プレイ方針は term `--auto` / web `?auto=1` と同一関数を共有し drift を防ぐ）。
pub fn run_headless(seed: u64, frames: u32) -> u32 {
    let mut game = Game::new(Config::default(), seed);
    for _ in 0..frames {
        if autopilot_should_flap(&game) {
            game.flap();
        }
        game.tick();
    }
    game.score()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_score() {
        // 決定論: 同一 (seed, frames) は常に同一スコア。
        assert_eq!(run_headless(3, 600), run_headless(3, 600));
        assert_eq!(run_headless(1, 600), run_headless(1, 600));
    }

    #[test]
    fn autopilot_scores_nonzero_golden() {
        // core 共有コントローラ（autopilot_should_flap）が隙間を追従する実測ゴールデン。
        // 序盤の軌道が seed 3 では従来と一致するためこの 600 フレーム値は 4 のまま。
        // 長時間走での堅牢性（全 seed 生存・1000 到達）は flappy-core 側の sweep テストで担保する。
        // ゴールデン値の定義はここ 1 箇所のみ（tests/headless.rs は score > 0 までに留める）。
        assert_eq!(run_headless(3, 600), 4);
    }
}
