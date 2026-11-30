use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use fluent_ui::gpui::{
    Hsla, IntoElement, ShapedLine, Styled, TextAlign, TextStyle, canvas, deferred, px,
};

const SAMPLE_COUNT: usize = 8;
const IDLE_GAP: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(crate) struct FrameRate {
    last_paint: Option<Instant>,
    intervals: VecDeque<Duration>,
    label: Option<(Option<u32>, TextStyle, ShapedLine)>,
}

impl FrameRate {
    fn sample(&mut self, now: Instant) -> Option<u32> {
        let interval = now - self.last_paint.replace(now)?;
        if interval >= IDLE_GAP {
            self.intervals.clear();
            return None;
        }
        if self.intervals.len() == SAMPLE_COUNT {
            self.intervals.pop_front();
        }
        self.intervals.push_back(interval);
        let seconds = self.intervals.iter().sum::<Duration>().as_secs_f64();
        (seconds > 0.).then(|| (self.intervals.len() as f64 / seconds).round() as u32)
    }
}

/// Samples the window's actual paint cadence without scheduling extra frames.
pub(crate) fn badge(
    frame_rate: Rc<RefCell<FrameRate>>,
    background: Hsla,
    foreground: Hsla,
) -> impl IntoElement {
    deferred(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let mut frame_rate = frame_rate.borrow_mut();
                let fps = frame_rate.sample(Instant::now());
                let mut style = window.text_style();
                style.color = foreground;
                if frame_rate
                    .label
                    .as_ref()
                    .is_none_or(|(last_fps, last_style, _)| {
                        *last_fps != fps || *last_style != style
                    })
                {
                    let label = fps.map_or_else(
                        || "Paint FPS —".to_owned(),
                        |fps| format!("Paint FPS {fps}"),
                    );
                    let run = style.to_run(label.len());
                    let line = window
                        .text_system()
                        .shape_line(label.into(), px(12.), &[run], None);
                    frame_rate.label = Some((fps, style, line));
                }
                if let Some((_, _, line)) = &frame_rate.label {
                    let _ = line.paint(
                        bounds.origin,
                        bounds.size.height,
                        TextAlign::Center,
                        Some(bounds.size.width),
                        window,
                        cx,
                    );
                }
            },
        )
        .absolute()
        .bottom(px(12.))
        .right(px(12.))
        .w(px(112.))
        .h(px(24.))
        .rounded(px(4.))
        .bg(background),
    )
    // Keep the readings visible over the dialog scrim. Canvas has no hitbox.
    .with_priority(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_recent_paint_intervals_and_resets_after_idle() {
        let mut rate = FrameRate::default();
        let mut now = Instant::now();
        assert_eq!(rate.sample(now), None);
        now += Duration::from_millis(20);
        assert_eq!(rate.sample(now), Some(50));
        for _ in 0..SAMPLE_COUNT {
            now += Duration::from_millis(40);
            rate.sample(now);
        }
        assert_eq!(rate.intervals.len(), SAMPLE_COUNT);
        now += Duration::from_millis(40);
        assert_eq!(rate.sample(now), Some(25));
        now += IDLE_GAP;
        assert_eq!(rate.sample(now), None);
        now += Duration::from_millis(10);
        assert_eq!(rate.sample(now), Some(100));
    }
}
