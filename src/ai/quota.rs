use laravel::cache;
use laravel::prelude::*;

use crate::models::User;

/// How many AI requests of one kind a user may make within any rolling hour.
pub const LIMIT: usize = 60;

const WINDOW_SECONDS: i64 = 3_600;

/// Limits each user to a number of AI requests of one kind within any rolling hour.
///
/// Only the timestamps of recent requests are cached, never their content.
pub struct Quota {
    name: &'static str,
    usage: &'static str,
}

/// The quota for translating texts.
pub const fn translations() -> Quota {
    Quota {
        name: "translation",
        usage: "translations",
    }
}

/// The quota for proposing alternatives.
pub const fn alternatives() -> Quota {
    Quota {
        name: "alternative",
        usage: "alternatives",
    }
}

/// The quota for reading texts aloud.
pub const fn speech() -> Quota {
    Quota {
        name: "speech",
        usage: "audio generations",
    }
}

impl Quota {
    /// Count a request for the user, failing with a `429` once the quota is used up.
    pub async fn consume(&self, user: &User) -> laravel::Result<()> {
        let key = format!("{}-quota:{}", self.name, user.id);
        let now = laravel::now().timestamp().as_second();

        let mut recent: Vec<i64> = cache::get::<Vec<i64>>(&key)
            .await?
            .unwrap_or_default()
            .into_iter()
            .filter(|moment| *moment > now - WINDOW_SECONDS)
            .collect();

        if recent.len() >= LIMIT {
            let oldest = recent.iter().min().copied().unwrap_or(now);

            return Err(self.exceeded(oldest + WINDOW_SECONDS - now));
        }

        recent.push(now);

        cache::put(&key, recent, WINDOW_SECONDS.seconds()).await?;

        Ok(())
    }

    fn exceeded(&self, available_in_seconds: i64) -> laravel::Error {
        let minutes = ((available_in_seconds as f64) / 60.0).ceil().max(1.0) as i64;
        let unit = if minutes == 1 { "minute" } else { "minutes" };

        laravel::abort_with(
            429,
            format!(
                "You've reached {LIMIT} {} this hour. Try again in {minutes} {unit}.",
                self.usage,
            ),
        )
        .with_header("retry-after", available_in_seconds.to_string())
    }
}
