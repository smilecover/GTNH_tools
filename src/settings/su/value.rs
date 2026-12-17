#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Bool,
    Count(i32, i32),
    Timer,
    BackupTimer,
    Choice(&'static [&'static str]),
}

impl Value {
    pub(super) fn detect(ty: &str, key: &str, raw: &str) -> Option<Self> {
        use Value::*;
        let kind = match (ty, key) {
            ("B", _) => Bool,
            ("I", "backups_to_keep" | "rtp_max_tries" | "chunksPerTick") => Count(1, i32::MAX),
            ("I", "compression_level") => Count(0, 9),
            ("I", "player_sleeping_percentage" | "vampire_sleep_percent") => Count(0, 100),
            ("I", "max_folder_size" | "spawn_radius" | "flip_game_rules_when_empty_seconds") => {
                Count(0, i32::MAX)
            }
            ("I", "button_daytime" | "button_nighttime") => Count(0, 23999),
            (
                "S",
                "enable_explosions" | "enable_pvp" | "enable_endermen" | "blockMobSpawningInClaims",
            ) => Choice(&["TRUE", "FALSE", "DEFAULT"]),
            ("S", "sidebar_buttons") => {
                Choice(&["DISABLED", "TOP_LEFT", "INVENTORY_SIDE", "UNLOCKED"])
            }
            ("S", "sidebar_placement") => Choice(&["GROUPED", "VERTICAL", "HORIZONTAL"]),
            ("S", "backup_timer") => BackupTimer,
            ("S", "notification_timer" | "shutdown_timer_start") => Timer,
            (
                "rank",
                "serverutilities.homes.max"
                | "serverutilities.claims.max_chunks"
                | "serverutilities.chunkloader.max_chunks",
            ) => Count(0, 30000),
            (
                "rank",
                "serverutilities.homes.cross_dim"
                | "serverutilities.claims.bypass_limits"
                | "default_player_rank"
                | "default_op_rank",
            ) => Bool,
            ("rank", "power" | "priority") => Count(0, i32::MAX),
            ("rank", "serverutilities.homes.cooldown" | "serverutilities.homes.warmup") => Timer,
            _ => return None,
        };
        match kind {
            Bool | Choice(_) if !kind.valid(raw) => None,
            _ => Some(kind),
        }
    }

    pub fn valid(self, input: &str) -> bool {
        match self {
            Self::Bool => matches!(input, "true" | "false"),
            Self::Choice(values) => values.contains(&input),
            Self::Count(min, max) => input.parse::<i32>().is_ok_and(|n| (min..=max).contains(&n)),
            Self::Timer | Self::BackupTimer => {
                let suffix = if self == Self::BackupTimer {
                    "smhdw"
                } else {
                    "smhd"
                };
                let Some(unit) = input.chars().last().filter(|c| suffix.contains(*c)) else {
                    return false;
                };
                let digits = input.trim_end_matches(unit);
                input.len() == digits.len() + 1
                    && digits.bytes().all(|c| c.is_ascii_digit())
                    && digits
                        .parse::<u32>()
                        .is_ok_and(|n| n > 0 || self == Self::Timer)
            }
        }
    }

    pub fn hint(self) -> String {
        match self {
            Self::Count(min, max) => format!("整数 {min} 至 {max}"),
            Self::Timer => "时间带单位，例如 0s、5s、1m、1h".into(),
            Self::BackupTimer => "正整数加 s、m、h、d 或 w，例如 30m".into(),
            _ => String::new(),
        }
    }
}
