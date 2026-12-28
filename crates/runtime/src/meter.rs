//! Limits how much memory a sandbox can have and says how much it has.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use wasmtime::{ResourceLimiter, Result, StoreLimits, StoreLimitsBuilder};

pub const MOST_MEMORY: usize = 64 << 20;

/// What a widget and its design use together, in bytes.
pub type Meter = Arc<AtomicUsize>;

/// The limits of one sandbox.
pub struct Limits {
    limits: StoreLimits,
    used: usize,
    meter: Meter,
}

impl Limits {
    pub fn new(meter: Meter) -> Self {
        Self {
            limits: StoreLimitsBuilder::new()
                .memory_size(MOST_MEMORY)
                .instances(16)
                .build(),
            used: 0,
            meter,
        }
    }
}

impl Drop for Limits {
    fn drop(&mut self) {
        self.meter.fetch_sub(self.used, Ordering::Relaxed);
    }
}

impl ResourceLimiter for Limits {
    fn memory_growing(&mut self, now: usize, wanted: usize, most: Option<usize>) -> Result<bool> {
        let allowed = self.limits.memory_growing(now, wanted, most)?;
        if allowed && most.is_none_or(|most| wanted <= most) {
            let more = wanted.saturating_sub(now);
            self.used += more;
            self.meter.fetch_add(more, Ordering::Relaxed);
        }
        Ok(allowed)
    }

    fn table_growing(&mut self, now: usize, wanted: usize, most: Option<usize>) -> Result<bool> {
        self.limits.table_growing(now, wanted, most)
    }

    fn instances(&self) -> usize {
        self.limits.instances()
    }

    fn tables(&self) -> usize {
        self.limits.tables()
    }

    fn memories(&self) -> usize {
        self.limits.memories()
    }
}
