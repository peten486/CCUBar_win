use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QuotaData {
    #[serde(default)]
    pub utilization: f64,
    #[serde(default)]
    pub remaining_minutes: u32,
    #[serde(default)]
    pub resets_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UsageSnapshot {
    #[serde(default)]
    pub five_hour: QuotaData,
    #[serde(default)]
    pub seven_day: QuotaData,
    #[serde(default)]
    pub seven_day_sonnet: QuotaData,
}

#[derive(Default)]
pub struct ThresholdState {
    pub fired_75: bool,
    pub fired_90: bool,
    pub last_resets_at: Option<String>,
}

pub struct AppState {
    pub session_key: Mutex<Option<String>>,
    pub org_id:      Mutex<Option<String>>,
    pub usage:       Mutex<Option<UsageSnapshot>>,
    pub last_poll_at: Mutex<Option<u64>>,
    pub last_error:   Mutex<Option<String>>,
    pub threshold:   Mutex<ThresholdState>,
    pub popover_shown_at: Mutex<Option<u64>>, // unix ms — blur-hide 디바운스
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            session_key: Mutex::new(None),
            org_id:      Mutex::new(None),
            usage:       Mutex::new(None),
            last_poll_at: Mutex::new(None),
            last_error:   Mutex::new(None),
            threshold:   Mutex::new(ThresholdState::default()),
            popover_shown_at: Mutex::new(None),
        }
    }
}
