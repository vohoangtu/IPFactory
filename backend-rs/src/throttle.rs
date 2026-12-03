//! 6 lần mỗi phút cho một cặp email + IP, cùng hạn mức login/register của PHP.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const LIMIT: usize = 6;
const WINDOW: Duration = Duration::from_secs(60);

static HITS: Mutex<Option<HashMap<String, Vec<Instant>>>> = Mutex::new(None);

pub fn allow(key: &str, now: Instant) -> bool {
    let mut guard = HITS.lock().expect("login throttle");
    let map = guard.get_or_insert_with(HashMap::new);
    let hits = map.entry(key.to_string()).or_default();
    let start = now.checked_sub(WINDOW).unwrap_or(now);
    hits.retain(|at| *at >= start);
    if hits.len() >= LIMIT {
        return false;
    }
    hits.push(now);
    true
}

pub fn key(email: &str, ip: &str) -> String {
    format!("{}|{}", email.trim().to_ascii_lowercase(), ip.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seventh_attempt_in_a_minute_is_rejected() {
        let now = Instant::now();
        let id = format!("throttle-{}@example.com|203.0.113.8", std::process::id());
        for _ in 0..LIMIT {
            assert!(allow(&id, now));
        }
        assert!(!allow(&id, now));
    }
}
