use super::{Gallery, SliderDragPreview};
use dynamic_aero2_for_gpui::text_input::{TextInput, TextInputEvent};
use dynamic_aero2_for_gpui::{ThemeKind, controls};
use gpui::{Context, Div, DragMoveEvent, Entity, KeyDownEvent, MouseButton, div, prelude::*, px};
use std::{cell::Cell, rc::Rc};

struct Property {
    label: &'static str,
    unit: &'static str,
    min: f32,
    max: f32,
    initial: f32,
    step: f32,
    decimals: usize,
}

const DRAWING_PROPERTY_COUNT: usize = 5;

const PROPERTIES: [Property; 7] = [
    Property {
        label: "X",
        unit: "px",
        min: -960.,
        max: 960.,
        initial: 0.,
        step: 1.,
        decimals: 0,
    },
    Property {
        label: "Y",
        unit: "px",
        min: -540.,
        max: 540.,
        initial: 0.,
        step: 1.,
        decimals: 0,
    },
    Property {
        label: "不透明度",
        unit: "%",
        min: 0.,
        max: 100.,
        initial: 100.,
        step: 1.,
        decimals: 0,
    },
    Property {
        label: "拡大率",
        unit: "%",
        min: 0.,
        max: 400.,
        initial: 100.,
        step: 1.,
        decimals: 0,
    },
    Property {
        label: "回転角",
        unit: "°",
        min: -180.,
        max: 180.,
        initial: 0.,
        step: 1.,
        decimals: 0,
    },
    Property {
        label: "フェードイン",
        unit: "秒",
        min: 0.,
        max: 5.,
        initial: 0.,
        step: 0.1,
        decimals: 1,
    },
    Property {
        label: "フェードアウト",
        unit: "秒",
        min: 0.,
        max: 5.,
        initial: 0.,
        step: 0.1,
        decimals: 1,
    },
];

struct Values {
    start: f32,
    end: Option<f32>,
}

pub(super) struct Inspector {
    values: [Values; PROPERTIES.len()],
    drawing_expanded: bool,
    timing_expanded: bool,
    flip: bool,
}

impl Default for Inspector {
    fn default() -> Self {
        Self {
            values: PROPERTIES.map(|property| Values {
                start: property.initial,
                end: None,
            }),
            drawing_expanded: true,
            timing_expanded: true,
            flip: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct SliderTarget {
    index: usize,
    endpoint: bool,
}

pub(super) type NumericInputs = [[Option<Entity<TextInput>>; 2]; PROPERTIES.len()];

fn numeric_input(
    target: SliderTarget,
    value: f32,
    theme: ThemeKind,
    cx: &mut Context<Gallery>,
) -> Entity<TextInput> {
    let property = &PROPERTIES[target.index];
    let input = cx.new(|cx| TextInput::new(property.format(value), theme, cx).right_aligned());
    cx.subscribe(&input, move |gallery, input, event, cx| {
        let current = gallery.inspector.value(target);
        let value = match event {
            TextInputEvent::Submit => property.parse(input.read(cx).text()).unwrap_or(current),
            TextInputEvent::Cancel => current,
        };
        gallery.update_property(target, value, cx);
    })
    .detach();
    input
}

impl Property {
    fn format(&self, value: f32) -> String {
        format!("{:.*}", self.decimals, value)
    }

    fn parse(&self, text: &str) -> Option<f32> {
        let value = text.trim().parse::<f32>().ok()?;
        if !value.is_finite() {
            return None;
        }
        let precision = 10_f32.powi(self.decimals as i32);
        let value = value.clamp(self.min, self.max);
        Some((value * precision).round() / precision)
    }

    fn value_at(&self, x: gpui::Pixels, bounds: gpui::Bounds<gpui::Pixels>) -> Option<f32> {
        let inset = controls::SLIDER_THUMB_INSET;
        let width = f32::from(bounds.size.width) - inset * 2.;
        if width <= 0. {
            return None;
        }
        let position = ((f32::from(x - bounds.left()) - inset) / width).clamp(0., 1.);
        let steps = (position * (self.max - self.min) / self.step).round();
        Some((self.min + steps * self.step).min(self.max))
    }
}

impl Gallery {
    pub(super) fn prepare_numeric_inputs(&mut self, cx: &mut Context<Self>) {
        for target in self.inspector.visible_targets() {
            let slot = &mut self.numeric_inputs[target.index][usize::from(target.endpoint)];
            if slot.is_none() {
                let value = self.inspector.value(target);
                *slot = Some(numeric_input(target, value, self.theme, cx));
            }
        }
    }

    fn update_property(&mut self, target: SliderTarget, value: f32, cx: &mut Context<Self>) {
        let changed = self.inspector.value(target) != value;
        self.inspector.set_value(target, value);
        if let Some(input) = &self.numeric_inputs[target.index][usize::from(target.endpoint)] {
            let text = PROPERTIES[target.index].format(value);
            if input.read(cx).text() != text {
                input.update(cx, |input, cx| input.set_text(text, cx));
            }
        }
        if changed {
            cx.notify();
        }
    }

    pub(super) fn inspector_panel(&self, cx: &Context<Self>) -> impl IntoElement {
        let drawing_header = controls::expander_header(
            "drawing-heading",
            "描画",
            self.inspector.drawing_expanded,
            true,
            self.theme,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.time_transition(if this.inspector.drawing_expanded {
                "close-drawing"
            } else {
                "open-drawing"
            });
            this.inspector.drawing_expanded = !this.inspector.drawing_expanded;
            cx.notify();
        }));
        let timing_header = controls::expander_header(
            "timing-heading",
            "フェード",
            self.inspector.timing_expanded,
            true,
            self.theme,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.time_transition(if this.inspector.timing_expanded {
                "close-timing"
            } else {
                "open-timing"
            });
            this.inspector.timing_expanded = !this.inspector.timing_expanded;
            cx.notify();
        }));
        div()
            .id("property-panel")
            .w_full()
            .max_w(px(580.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(10.))
            .child(
                div()
                    .h(px(27.))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(property_label("名前"))
                    .child(self.clip_name.clone()),
            )
            .child(drawing_header)
            .when(self.inspector.drawing_expanded, |panel| {
                let flip =
                    controls::toggle_button("flip-horizontal", "", self.inspector.flip, self.theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.inspector.flip = !this.inspector.flip;
                            cx.notify();
                        }));
                panel.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .children(
                            (0..DRAWING_PROPERTY_COUNT).map(|index| self.property_rows(index, cx)),
                        )
                        .child(
                            div()
                                .h(px(24.))
                                .flex()
                                .items_center()
                                .child(property_label("左右反転"))
                                .child(flip),
                        ),
                )
            })
            .child(timing_header)
            .when(self.inspector.timing_expanded, |panel| {
                panel.child(
                    div().flex().flex_col().gap(px(3.)).children(
                        (DRAWING_PROPERTY_COUNT..PROPERTIES.len())
                            .map(|index| self.property_rows(index, cx)),
                    ),
                )
            })
    }

    fn property_rows(&self, index: usize, cx: &Context<Self>) -> Div {
        let property = &PROPERTIES[index];
        let values = &self.inspector.values[index];
        let animate = index < DRAWING_PROPERTY_COUNT;
        let animation = controls::button(
            ("animation-mode", index),
            if values.end.is_some() {
                "直線"
            } else {
                "なし"
            },
            self.theme,
        )
        .focusable()
        .tab_stop(true)
        .on_click(cx.listener(move |this, _, _, cx| {
            let values = &mut this.inspector.values[index];
            if values.end.take().is_some() {
                cx.notify();
            } else {
                let start = values.start;
                values.end = Some(start);
                this.update_property(
                    SliderTarget {
                        index,
                        endpoint: true,
                    },
                    start,
                    cx,
                );
                cx.notify();
            }
        }));
        div()
            .flex()
            .flex_col()
            .gap(px(3.))
            .child(
                self.property_row(index, false, property.label, values.start, cx)
                    .when(animate, |row| row.child(animation))
                    .when(!animate, |row| row.child(div().w(px(56.)).flex_shrink_0())),
            )
            .when_some(values.end, |rows, end| {
                rows.child(
                    self.property_row(index, true, "終点", end, cx)
                        .child(div().w(px(56.)).flex_shrink_0()),
                )
            })
    }

    fn property_row(
        &self,
        index: usize,
        endpoint: bool,
        label: &'static str,
        value: f32,
        cx: &Context<Self>,
    ) -> Div {
        let target = SliderTarget { index, endpoint };
        let property = &PROPERTIES[index];
        let slider_bounds = Rc::new(Cell::new(None));
        let bounds_for_click = slider_bounds.clone();
        let slider_id = ("property-slider", index * 2 + usize::from(endpoint));
        let slider = controls::slider(
            slider_id,
            (value - property.min) / (property.max - property.min),
            self.theme,
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                if let Some(value) = bounds_for_click
                    .get()
                    .and_then(|bounds| property.value_at(event.position.x, bounds))
                {
                    this.update_property(target, value, cx);
                }
            }),
        )
        .on_drag(target, |_, _, _, cx| cx.new(|_| SliderDragPreview))
        .on_drag_move(
            cx.listener(move |this, event: &DragMoveEvent<SliderTarget>, _, cx| {
                if *event.drag(cx) == target
                    && let Some(value) = property.value_at(event.event.position.x, event.bounds)
                {
                    this.update_property(target, value, cx);
                }
            }),
        )
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            let multiplier = if event.keystroke.modifiers.shift {
                10.
            } else {
                1.
            };
            let current = this.inspector.value(target);
            let value = match event.keystroke.key.as_str() {
                "left" | "down" => current - property.step * multiplier,
                "right" | "up" => current + property.step * multiplier,
                "home" => property.min,
                "end" => property.max,
                _ => return,
            };
            this.update_property(target, value.clamp(property.min, property.max), cx);
            window.prevent_default();
            cx.stop_propagation();
        }));

        div()
            .h(px(27.))
            .flex()
            .items_center()
            .gap(px(4.))
            .child(property_label(label))
            .child(
                div().w(px(62.)).flex().flex_shrink_0().children(
                    self.numeric_inputs[index][usize::from(endpoint)]
                        .iter()
                        .cloned(),
                ),
            )
            .child(div().w(px(20.)).flex_shrink_0().child(property.unit))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .min_w(px(24.))
                    .child(slider)
                    .on_children_prepainted(move |bounds, _, _| {
                        slider_bounds.set(bounds.first().copied())
                    }),
            )
    }
}

impl Inspector {
    fn visible_targets(&self) -> impl Iterator<Item = SliderTarget> + '_ {
        (0..PROPERTIES.len())
            .filter(|&index| {
                if index < DRAWING_PROPERTY_COUNT {
                    self.drawing_expanded
                } else {
                    self.timing_expanded
                }
            })
            .flat_map(|index| {
                let start = SliderTarget {
                    index,
                    endpoint: false,
                };
                let end = self.values[index].end.map(|_| SliderTarget {
                    index,
                    endpoint: true,
                });
                std::iter::once(start).chain(end)
            })
    }

    fn value(&self, target: SliderTarget) -> f32 {
        let values = &self.values[target.index];
        if target.endpoint {
            values.end.unwrap_or(values.start)
        } else {
            values.start
        }
    }

    fn set_value(&mut self, target: SliderTarget, value: f32) {
        let values = &mut self.values[target.index];
        if target.endpoint {
            if let Some(end) = &mut values.end {
                *end = value;
            }
        } else {
            values.start = value;
        }
    }
}

fn property_label(label: &'static str) -> Div {
    div().w(px(108.)).flex_shrink_0().pl(px(8.)).child(label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Bounds, point, size};

    #[test]
    fn slider_position_uses_thumb_insets_and_clamps_to_range() {
        let bounds = Bounds::new(point(px(20.), px(0.)), size(px(111.), px(19.)));
        let x = &PROPERTIES[0];
        assert_eq!(x.value_at(px(20.), bounds), Some(-960.));
        assert_eq!(x.value_at(px(75.5), bounds), Some(0.));
        assert_eq!(x.value_at(px(140.), bounds), Some(960.));
        assert_eq!(PROPERTIES[5].value_at(px(75.5), bounds), Some(2.5));
    }

    #[test]
    fn typed_values_use_property_bounds_and_precision() {
        assert_eq!(PROPERTIES[0].parse(" -42 "), Some(-42.));
        assert_eq!(PROPERTIES[2].parse("150"), Some(100.));
        assert_eq!(PROPERTIES[5].parse("1.28"), Some(1.3));
        assert_eq!(PROPERTIES[0].parse("NaN"), None);
        assert_eq!(PROPERTIES[0].parse("inf"), None);
        assert_eq!(PROPERTIES[0].parse("-"), None);
    }

    #[test]
    fn input_targets_skip_folded_sections_and_unused_endpoints() {
        let mut inspector = Inspector::default();
        assert_eq!(inspector.visible_targets().count(), PROPERTIES.len());
        inspector.values[0].end = Some(10.);
        assert_eq!(inspector.visible_targets().count(), PROPERTIES.len() + 1);
        inspector.drawing_expanded = false;
        assert_eq!(
            inspector.visible_targets().count(),
            PROPERTIES.len() - DRAWING_PROPERTY_COUNT
        );
        inspector.timing_expanded = false;
        assert_eq!(inspector.visible_targets().count(), 0);
    }

    #[test]
    fn editing_endpoint_preserves_the_start_value() {
        let mut inspector = Inspector::default();
        inspector.values[0].end = Some(0.);
        inspector.set_value(
            SliderTarget {
                index: 0,
                endpoint: true,
            },
            21.,
        );
        assert_eq!(inspector.values[0].start, 0.);
        assert_eq!(inspector.values[0].end, Some(21.));
    }
}
