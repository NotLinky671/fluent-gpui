use nsh_core::prelude::*;

use crate::{Accessibility, accessibility::Palette, button};

const MAX_VIEWPORT_WIDTH: f32 = 960.0;
const SLIDE_WIDTH: f32 = 292.0;
const GAP: f32 = 12.0;
const STRIDE: f32 = SLIDE_WIDTH + GAP;
const STEPS: usize = 72;
const DURATION_MS: f32 = 1200.0;

/// Content of a slide and its visual previews.
#[derive(Clone, Debug)]
pub struct CarouselSlide {
    title: &'static str,
    description: &'static str,
    background: u32,
}

impl CarouselSlide {
    /// Creates a passive slide for the prototype carousel.
    pub const fn new(title: &'static str, description: &'static str, background: u32) -> Self {
        Self {
            title,
            description,
            background,
        }
    }
}

fn slide_view(slide: &CarouselSlide, palette: Palette) -> impl IntoElement {
    view()
        .flex_none()
        .w(px(SLIDE_WIDTH))
        .h(px(152.0))
        .justify_center()
        .gap_2()
        .p_5()
        .rounded(px(8.0))
        .bg(if palette.high_contrast {
            palette.surface
        } else {
            let light = rgb(slide.background).to_hsla();
            AdaptiveColor::new(light, light.lightness(0.23))
        })
        .when(palette.high_contrast, |view| {
            view.border_1().border_color(palette.border)
        })
        .child(
            text(slide.title)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(22.0))
                .text_color(palette.ink),
        )
        .child(
            text(slide.description)
                .text_size(px(14.0))
                .text_color(palette.muted),
        )
}

fn trip_frames(from: f32, to: f32) -> [Keyframe; STEPS + 1] {
    let mut positions = [0.0_f64; STEPS + 1];
    let mut velocity = 0.0;
    for index in 1..=STEPS {
        let previous = positions[index - 1];
        // Embla 8.6 ScrollBody, with Fluent's duration and friction.
        velocity = (velocity + (1.0 - previous) / 25.0) * 0.68;
        positions[index] = previous + velocity;
    }
    std::array::from_fn(|index| {
        let progress = (positions[index] / positions[STEPS]) as f32;
        Keyframe::at(index as f32 / STEPS as f32, from + (to - from) * progress)
    })
}

/// A centered, keyboard-operable carousel with passive wraparound previews.
pub fn carousel(slides: Vec<CarouselSlide>) -> impl IntoElement {
    let accessibility = Accessibility::current();
    let palette = accessibility.palette;
    let slides = std::rc::Rc::from(slides.into_boxed_slice()) as std::rc::Rc<[CarouselSlide]>;
    let count = slides.len();
    let selected = signal(0_usize);
    let focused = signal(false);
    let generation = signal(0_u64);
    let destination = signal(0.0_f32);
    let position = animated_value(0.0);
    let center = animated_value(0.0);
    let displayed = selected;
    effect(move || {
        if accessibility.reduced_motion() {
            let target = untracked(|| selected.get()) as f32;
            generation.update(|id| *id = id.wrapping_add(1));
            destination.set(target);
            position.set(target);
        }
    });
    let move_by = move |delta: i32| {
        if count < 2 {
            return;
        }
        let to = destination.get() + delta as f32;
        let target = to.rem_euclid(count as f32);
        destination.set(to);
        selected.set(target as usize);
        generation.update(|id| *id = id.wrapping_add(1));
        let id = generation.get();
        if accessibility.reduced_motion() {
            destination.set(target);
            position.set(target);
            return;
        }
        position.stop();
        spawn(async move {
            let from = position.value().await;
            if generation.get() != id {
                return;
            }
            let end = position.keyframes(
                trip_frames(from, to),
                KeyframeTiming::new(DURATION_MS).easing(Easing::Linear),
            );
            if end.await && generation.get() == id {
                destination.set(target);
                position.set(target);
            }
        });
    };
    // Extra copies keep both peeks covered at the wrap seam with two slides.
    let track_items = if count > 1 { count * 5 } else { count };
    let middle_copy = if count > 1 { (count * 2) as f32 } else { 0.0 };
    let track_offset = position
        .modulo(count.max(1) as f32)
        .add(middle_copy)
        .mul(-STRIDE)
        .add(&center);
    let mut track = view()
        .absolute()
        .top_0()
        .left_0()
        .flex_row()
        .gap(px(GAP))
        .w(px(if count == 0 {
            0.0
        } else {
            STRIDE * track_items as f32 - GAP
        }))
        .bind_translate_x(&track_offset)
        .accessibility_elements_hidden(true);
    for slide in slides.iter().cycle().take(track_items) {
        track = track.child(slide_view(slide, palette));
    }
    let label_slides = slides.clone();
    let focus_surface = view()
        .h(px(154.0))
        .relative()
        .overflow_hidden()
        .rounded(px(8.0))
        .border_1()
        .border_color(move || {
            if focused.get() {
                palette.focus
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .focusable(count > 1)
        .role(AccessibilityRole::Group)
        .label(move || {
            SharedString::from(match label_slides.get(displayed.get()) {
                Some(slide) => format!(
                    "Carousel, slide {} of {count}. {}. {}",
                    displayed.get() + 1,
                    slide.title,
                    slide.description
                ),
                None => "Empty carousel".to_owned(),
            })
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_layout(move |bounds: &Bounds<Points>| {
            center.set((bounds.size.width.0 - SLIDE_WIDTH) / 2.0)
        })
        .on_key_down(move |event: &KeyEvent| {
            if event.repeat || event.modifiers != Default::default() {
                return;
            }
            match event.key.as_str() {
                "ArrowLeft" => move_by(-1),
                "ArrowRight" => move_by(1),
                _ => {}
            }
        })
        .child(track);
    view()
        .w_full()
        .max_w(px(MAX_VIEWPORT_WIDTH))
        .self_center()
        .gap_3()
        .child(focus_surface)
        .child(when(
            move || count > 1,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(button("Previous", false, true, move || move_by(-1)))
                    .child(
                        text(move || format!("{} / {count}", selected.get() + 1))
                            .text_size(px(14.0))
                            .text_color(palette.ink),
                    )
                    .child(button("Next", false, true, move || move_by(1)))
            },
        ))
}
