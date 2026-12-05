//! The WinUI AnimatedChevronDownSmallVisualSource trajectory. NSH owns
//! activation; these offsets only affect the decorative 12 DIP glyph.

use std::collections::VecDeque;

use nsh_core::prelude::*;

use crate::FluentTheme;

const FRAME_MS: f32 = 1000.0 / 60.0;
const PRESS_END: f32 = 9.05;
const RELEASE_FRAMES: f32 = 18.0;
const REBOUND_FRAME: f32 = 15.0 - 10.05;
const DOWN: f32 = 1.875;
const UP: f32 = -0.75;
const QUEUE_LENGTH: usize = 4;

fn keyframes(pressed: bool) -> ([Keyframe; 3], KeyframeTiming) {
    let (frames, duration) = if pressed {
        (
            [
                Keyframe::at(0.0, 0.0).ease(Easing::Bezier(0.167, 0.167, 0.65, 1.0)),
                Keyframe::at(9.0 / PRESS_END, DOWN),
                Keyframe::at(1.0, DOWN),
            ],
            PRESS_END,
        )
    } else {
        // Composition plays frames 10.05..28.05, cropping both Béziers.
        // These are the renormalized control points of those subcurves.
        (
            [
                Keyframe::at(0.0, 1.874_709_7).ease(Easing::Bezier(
                    0.547_914_6,
                    0.012_021_93,
                    0.749_011_16,
                    1.0,
                )),
                Keyframe::at(REBOUND_FRAME / RELEASE_FRAMES, UP).ease(Easing::Bezier(
                    0.366_712_93,
                    0.0,
                    0.017_122_68,
                    0.955_390_6,
                )),
                Keyframe::at(1.0, -0.001_207_26),
            ],
            RELEASE_FRAMES,
        )
    };
    (
        frames,
        KeyframeTiming::new(duration * FRAME_MS).easing(Easing::Linear),
    )
}

#[derive(Default)]
struct Transitions {
    requested: bool,
    running: bool,
    generation: u64,
    pending: VecDeque<bool>,
}

impl Transitions {
    fn push(&mut self, pressed: bool) -> Option<bool> {
        if self.requested == pressed {
            return None;
        }
        self.requested = pressed;
        if !self.running {
            return Some(pressed);
        }
        // QueueOne finishes a normal press before playing its release. At
        // capacity it starts the oldest queued transition without waiting.
        let next = (self.pending.len() == QUEUE_LENGTH)
            .then(|| self.pending.pop_front().expect("full chevron queue"));
        self.pending.push_back(pressed);
        next
    }
}

#[derive(Clone, Copy)]
pub(super) struct ChevronMotion {
    pub(super) offset: AnimatedValue,
    state: Stored<Transitions>,
    owner: Owner,
    theme: FluentTheme,
}

impl ChevronMotion {
    pub(super) fn new(theme: FluentTheme, disabled: Prop<bool>, pressed: Signal<bool>) -> Self {
        let motion = Self {
            offset: animated_value(0.0),
            state: stored(Transitions::default()),
            owner: Owner::current(),
            theme,
        };
        effect(move || {
            let disabled = disabled.get();
            let pressed_now = pressed.get() && !disabled;
            if disabled && pressed.get_untracked() {
                pressed.set(false);
            }
            motion.update(pressed_now);
        });
        motion
    }

    pub(super) fn tap(self) {
        if !self.theme.reduced_motion() {
            self.update(true);
            self.update(false);
        }
    }

    fn update(self, pressed: bool) {
        if self.theme.reduced_motion() {
            let stop = self.state.with(|state| {
                let changed = state.running || state.requested != pressed;
                state.generation = state.generation.wrapping_add(1);
                state.running = false;
                state.requested = pressed;
                state.pending.clear();
                changed
            });
            if stop {
                self.offset.stop();
                self.offset.set(if pressed { DOWN } else { 0.0 });
            }
        } else if let Some(next) = self.state.with(|state| state.push(pressed)) {
            self.play(next);
        }
    }

    fn play(self, pressed: bool) {
        let id = self.state.with(|state| {
            state.running = true;
            state.generation = state.generation.wrapping_add(1);
            state.generation
        });
        let (frames, timing) = keyframes(pressed);
        let end = self.offset.keyframes(frames, timing);
        // Keep the continuation with the component: releasing the pointer
        // reruns the state effect, which would cancel a task owned by it.
        self.owner.run(|| {
            spawn(async move {
                if !end.await {
                    return;
                }
                let Some(next) = self.state.with(|state| {
                    if id != state.generation {
                        return None;
                    }
                    state.running = false;
                    Some(state.pending.pop_front())
                }) else {
                    return;
                };
                if let Some(next) = next {
                    self.play(next);
                } else if !pressed {
                    // The marker stops 0.0012 DIP above neutral.
                    self.offset.set(0.0);
                }
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chevron_uses_the_winui_marker_times_and_poses() {
        let (press, press_timing) = keyframes(true);
        let (release, release_timing) = keyframes(false);
        assert!((press_timing.duration_ms - 150.833_33).abs() < 0.001);
        assert_eq!(
            [press[0].value, press[1].value, press[2].value],
            [0.0, 1.875, 1.875]
        );
        assert!((release_timing.duration_ms - 300.0).abs() < 0.001);
        assert!((release[1].offset.unwrap() * release_timing.duration_ms - 82.5).abs() < 0.001);
        assert_eq!(release[1].value, -0.75);
        assert!(release[2].value.abs() < 0.002);
    }

    #[test]
    fn quick_release_and_repress_wait_for_the_active_segment() {
        let mut state = Transitions::default();
        assert_eq!(state.push(true), Some(true));
        state.running = true;
        assert_eq!(state.push(false), None);
        assert_eq!(state.push(false), None);
        assert_eq!(state.push(true), None);
        assert_eq!(state.push(false), None);
        assert_eq!(state.push(true), None);
        assert_eq!(state.push(false), Some(false));
        assert_eq!(state.pending, [true, false, true, false]);
    }
}
