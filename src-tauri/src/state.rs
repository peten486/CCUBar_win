use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QuotaData {
    pub utilization: f64,
    pub remaining_minutes: u32,
    pub resets_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UsageSnapshot {
    pub five_hour: QuotaData,
    pub seven_day: QuotaData,
    pub seven_day_sonnet: QuotaData,
}

pub struct ThresholdState {
    pub fired_75: bool,
    pub fired_90: bool,
    pub last_resets_at: Option<String>,
}

impl Default for ThresholdState {
    fn default() -> Self {
        Self {
            fired_75: false,
            fired_90: false,
            last_resets_at: None,
        }
    }
}

pub struct AppState {
    pub usage: Mutex<Option<UsageSnapshot>>,
    pub bridge_port: Mutex<u16>,
    pub threshold: Mutex<ThresholdState>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            usage: Mutex::new(None),
            bridge_port: Mutex::new(7823),
            threshold: Mutex::new(ThresholdState::default()),
        }
    }
}
