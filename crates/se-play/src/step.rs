//! Real time in, fixed simulation steps out, with every input edge delivered
//! to exactly one of them.

use se_vm::input::{Keys, Pad, GESTURE_NONE};

/// Steps one draw may run: a stall never makes the game race to catch up.
pub const MAX_STEPS: u32 = 4;

/// How many fixed steps real time `dt` buys against the carried-over
/// remainder `acc`, and the remainder left after taking them.
pub fn advance_steps(acc: f32, dt: f32) -> (u32, f32) {
    let acc = acc + dt.min(0.25);
    let steps = ((acc / se_vm::clock::STEP) as u32).min(MAX_STEPS);
    (steps, acc - steps as f32 * se_vm::clock::STEP)
}

/// Input once a tick has seen it: what is held stays, what happened is spent.
pub fn spent(keys: Keys) -> Keys {
    Keys { pressed: 0, released: 0, gesture: GESTURE_NONE, gesture_at: [0.0; 2], ..keys }
}

/// `now`, plus whatever happened on draws that ran no tick.
pub fn carry(pending: Keys, now: Keys) -> Keys {
    let fresh = now.gesture != GESTURE_NONE;
    Keys {
        pressed: now.pressed | pending.pressed,
        released: now.released | pending.released,
        gesture: if fresh { now.gesture } else { pending.gesture },
        gesture_at: if fresh { now.gesture_at } else { pending.gesture_at },
        ..now
    }
}

fn carry_pad(pending: Pad, now: Pad) -> Pad {
    Pad { pressed: now.pressed | pending.pressed, released: now.released | pending.released, ..now }
}

/// What one draw should run.
#[derive(Clone, Copy, Debug)]
pub struct Draw {
    pub steps: u32,
    keys: Keys,
    pad: Pad,
}

impl Draw {
    /// The keyboard and touch tick `i` of this draw should see. With no tick
    /// to run, `keys(0)` is what to show a recording-only frame.
    pub fn keys(&self, i: u32) -> Keys {
        if i == 0 { self.keys } else { spent(self.keys) }
    }

    pub fn pad(&self, i: u32) -> Pad {
        if i == 0 { self.pad } else { Pad { pressed: 0, released: 0, ..self.pad } }
    }
}

#[derive(Default)]
pub struct Stepper {
    acc: f32,
    keys: Keys,
    pad: Pad,
}

impl Stepper {
    /// Forget elapsed time and unseen edges: a new game, a load, or a pause.
    pub fn reset(&mut self) {
        *self = Stepper::default();
    }

    pub fn draw(&mut self, dt: f32, keys: Keys, pad: Pad) -> Draw {
        let (steps, acc) = advance_steps(self.acc, dt);
        self.acc = acc;
        let out = Draw { steps, keys: carry(self.keys, keys), pad: carry_pad(self.pad, pad) };
        self.keys = if steps == 0 { out.keys } else { Keys::default() };
        self.pad = if steps == 0 { out.pad } else { Pad::default() };
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use se_vm::clock::STEP;

    #[test]
    fn an_edge_reaches_exactly_one_tick() {
        let press = Keys { down: 1, pressed: 1, gesture: 1, ..Default::default() };
        let mut s = Stepper::default();
        // Too soon for a tick: nothing is lost.
        assert_eq!(s.draw(STEP * 0.4, press, Pad::default()).steps, 0);
        let held = Keys { down: 1, ..Default::default() };
        let d = s.draw(STEP * 2.0, held, Pad::default());
        assert_eq!(d.steps, 2);
        assert_eq!((d.keys(0).pressed, d.keys(0).gesture), (1, 1));
        assert_eq!((d.keys(1).pressed, d.keys(1).gesture, d.keys(1).down), (0, 0, 1));
        // And it is not owed again.
        assert_eq!(s.draw(STEP, held, Pad::default()).keys(0).pressed, 0);
    }

    #[test]
    fn a_stall_runs_at_most_four_steps() {
        assert_eq!(advance_steps(0.0, 10.0).0, MAX_STEPS);
    }
}
