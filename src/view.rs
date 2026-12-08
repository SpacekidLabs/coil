//! What the editor shows, written by the audio thread once a block with relaxed atomics:
//! the loudest voice's twist, brightness and harmonics, how many voices play, and whether an
//! MTS-ESP master is there.

use crate::engine::{Snapshot, SHOWN};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

pub struct View {
    voices: AtomicUsize,
    tau: AtomicU32,
    sigma: AtomicU32,
    level: AtomicU32,
    stretch: AtomicU32,
    offset: Vec<AtomicU32>,
    gain: Vec<AtomicU32>,
    mts: AtomicBool,
}

impl Default for View {
    fn default() -> Self {
        Self {
            voices: AtomicUsize::new(0),
            tau: AtomicU32::new(0),
            sigma: AtomicU32::new(0),
            level: AtomicU32::new(0),
            stretch: AtomicU32::new(1f32.to_bits()),
            offset: (0..SHOWN).map(|_| AtomicU32::new(0)).collect(),
            gain: (0..SHOWN).map(|_| AtomicU32::new(0)).collect(),
            mts: AtomicBool::new(false),
        }
    }
}

fn put(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}

fn get(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

impl View {
    /// Audio thread.
    pub fn publish(&self, s: &Snapshot, mts: bool) {
        self.voices.store(s.voices, Ordering::Relaxed);
        put(&self.tau, s.tau);
        put(&self.sigma, s.sigma);
        put(&self.level, s.level);
        put(&self.stretch, s.stretch);
        for k in 0..SHOWN {
            put(&self.offset[k], s.offset[k]);
            put(&self.gain[k], s.gain[k]);
        }
        self.mts.store(mts, Ordering::Relaxed);
    }

    /// Editor.
    pub fn read(&self) -> Snapshot {
        let mut s = Snapshot {
            voices: self.voices.load(Ordering::Relaxed),
            tau: get(&self.tau),
            sigma: get(&self.sigma),
            level: get(&self.level),
            stretch: get(&self.stretch),
            ..Snapshot::default()
        };
        for k in 0..SHOWN {
            s.offset[k] = get(&self.offset[k]);
            s.gain[k] = get(&self.gain[k]);
        }
        s
    }

    pub fn mts(&self) -> bool {
        self.mts.load(Ordering::Relaxed)
    }
}
