mod inspector;

use dynamic_aero2_for_gpui::controls::ButtonState;
use dynamic_aero2_for_gpui::text_input::{self, TextInput};
use dynamic_aero2_for_gpui::{ThemeKind, color_resource, controls};
use gpui::{
    App, Application, Context, Div, Entity, Render, Window, WindowBounds, WindowOptions, anchored,
    deferred, div, prelude::*, px, relative, size,
};

use std::{cell::Cell, rc::Rc, time::Instant};

const FORMATS: [&str; 3] = ["MP4", "WebM", "MOV"];

struct TransitionTiming {
    operation: &'static str,
    action: Instant,
    render: Instant,
    build_done: Cell<Option<Instant>>,
    layout_done: Cell<Option<Instant>>,
    prepaint_done: Cell<Option<Instant>>,
}

impl TransitionTiming {
    fn start_marker(timing: &Rc<Self>) -> impl IntoElement {
        let layout = timing.clone();
        let prepaint = timing.clone();
        gpui::canvas(
            move |_, _, _| layout.layout_done.set(Some(Instant::now())),
            move |_, (), _, _| prepaint.prepaint_done.set(Some(Instant::now())),
        )
        .absolute()
        .size(px(1.))
    }

    fn end_marker(timing: &Rc<Self>) -> impl IntoElement {
        let timing = timing.clone();
        gpui::canvas(|_, _, _| (), move |_, (), _, _| timing.log(Instant::now()))
            .absolute()
            .size(px(1.))
    }

    fn log(&self, ready: Instant) {
        let total = milliseconds(ready - self.render);
        let queue = milliseconds(self.render - self.action);
        let action_to_scene = milliseconds(ready - self.action);
        if let (Some(build), Some(layout), Some(prepaint)) = (
            self.build_done.get(),
            self.layout_done.get(),
            self.prepaint_done.get(),
        ) {
            eprintln!(
                "[aero-timing] {} queue={queue:.2} ms cpu-frame={total:.2} ms action-to-scene={action_to_scene:.2} ms build={:.2} ms layout={:.2} ms prepaint={:.2} ms paint={:.2} ms",
                self.operation,
                milliseconds(build - self.render),
                milliseconds(layout - build),
                milliseconds(prepaint - layout),
                milliseconds(ready - prepaint),
            );
        } else {
            eprintln!(
                "[aero-timing] {} queue={queue:.2} ms cpu-frame={total:.2} ms action-to-scene={action_to_scene:.2} ms",
                self.operation,
            );
        }
    }
}

fn milliseconds(duration: std::time::Duration) -> f64 {
    duration.as_secs_f64() * 1000.
}

struct Gallery {
    theme: ThemeKind,
    font_family: &'static str,
    combo_selection: usize,
    highlighted_format: Option<usize>,
    clicks: u32,
    slider_value: f32,
    toggle_enabled: bool,
    checked: bool,
    expanded: bool,
    show_inspector: bool,
    inspector: inspector::Inspector,
    radio_selection: usize,
    clip_name: Entity<TextInput>,
    numeric_inputs: inspector::NumericInputs,
    effect_selection: usize,
    controls_scroll: gpui::ScrollHandle,
    inspector_scroll: gpui::ScrollHandle,
    trace_timing: bool,
    pending_timing: Option<(&'static str, Instant)>,
}

impl Gallery {
    fn new(theme: ThemeKind, cx: &mut Context<Self>) -> Self {
        // The inspector mixes Japanese labels and numbers. Prefer a face that covers both.
        let font_names = cx.text_system().all_font_names();
        let font_family = ["Noto Sans CJK JP", "Noto Sans JP"]
            .into_iter()
            .find(|family| font_names.iter().any(|name| name == family))
            .unwrap_or("sans-serif");
        Self {
            theme,
            font_family,
            combo_selection: 0,
            highlighted_format: None,
            clicks: 0,
            slider_value: 0.62,
            toggle_enabled: true,
            checked: false,
            expanded: true,
            show_inspector: false,
            inspector: inspector::Inspector::default(),
            radio_selection: 0,
            clip_name: cx.new(|cx| TextInput::new("サンプルクリップ", theme, cx)),
            numeric_inputs: Default::default(),
            effect_selection: 0,
            controls_scroll: gpui::ScrollHandle::new(),
            inspector_scroll: gpui::ScrollHandle::new(),
            trace_timing: std::env::var_os("DYNAMIC_AERO_TIMINGS")
                .is_some_and(|value| value == "1"),
            pending_timing: None,
        }
    }

    fn reset_samples(&mut self, cx: &mut Context<Self>) {
        let show_inspector = self.show_inspector;
        *self = Self::new(self.theme, cx);
        self.show_inspector = show_inspector;
    }

    fn time_transition(&mut self, operation: &'static str) {
        if self.trace_timing {
            self.pending_timing = Some((operation, Instant::now()));
        }
    }

    fn format_dropdown(&self, cx: &Context<Self>) -> Div {
        let trigger = controls::combo_box_trigger(
            "format-combo",
            FORMATS[self.combo_selection],
            self.theme,
            self.highlighted_format.is_some(),
        )
        .w_full()
        .on_click(cx.listener(|this, event, _, cx| {
            if let Some(index) = this.highlighted_format.take() {
                if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                    this.combo_selection = index;
                }
            } else {
                this.highlighted_format = Some(this.combo_selection);
            }
            cx.notify();
        }))
        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
            match (event.keystroke.key.as_str(), this.highlighted_format) {
                ("down" | "up", None) => {
                    this.highlighted_format = Some(this.combo_selection);
                }
                ("down", Some(index)) => {
                    this.highlighted_format = Some((index + 1).min(FORMATS.len() - 1));
                }
                ("up", Some(index)) => {
                    this.highlighted_format = Some(index.saturating_sub(1));
                }
                ("home", Some(_)) => this.highlighted_format = Some(0),
                ("end", Some(_)) => this.highlighted_format = Some(FORMATS.len() - 1),
                ("escape", Some(_)) => this.highlighted_format = None,
                ("tab", Some(_)) => {
                    this.highlighted_format = None;
                    cx.notify();
                    return;
                }
                _ => return,
            }
            window.prevent_default();
            cx.stop_propagation();
            cx.notify();
        }));

        let width = px(132.);
        let combo = div().relative().w(width).flex_shrink_0().child(trigger);
        let Some(highlighted) = self.highlighted_format else {
            return combo;
        };
        let trigger_bounds = Rc::new(Cell::new(None::<gpui::Bounds<gpui::Pixels>>));
        let bounds_for_dismissal = trigger_bounds.clone();
        let options = FORMATS.into_iter().enumerate().map(|(index, format)| {
            controls::combo_box_option(
                ("format-option", index),
                format,
                highlighted == index,
                self.theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.combo_selection = index;
                this.highlighted_format = None;
                cx.notify();
            }))
        });
        let popup = controls::combo_box_popup(self.theme)
            .id("format-popup")
            .w(width)
            .children(options)
            .on_mouse_down_out(
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    // The trigger handles its own dismissal. Keep the list open until its click fires.
                    if !bounds_for_dismissal
                        .get()
                        .is_some_and(|bounds| bounds.contains(&event.position))
                    {
                        this.highlighted_format = None;
                        cx.notify();
                    }
                }),
            );
        combo
            .on_children_prepainted(move |bounds, _, _| {
                trigger_bounds.set(bounds.first().copied());
            })
            .child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(relative(1.))
                    .child(deferred(anchored().snap_to_window().child(popup))),
            )
    }

    fn control_samples(&self, cx: &Context<Self>) -> Div {
        let palette = self.theme.palette();
        let radio_options = ["画面中央", "左上"]
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                controls::radio_button(
                    ("radio-option", index),
                    label,
                    self.radio_selection == index,
                    true,
                    self.theme,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.radio_selection = index;
                    cx.notify();
                }))
            });
        let effect_items = ["ぼかし", "色調補正", "フェード"]
            .into_iter()
            .enumerate()
            .map(|(index, effect)| {
                controls::list_box_item(
                    ("effect-option", index),
                    effect,
                    self.effect_selection == index,
                    self.theme,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.effect_selection = index;
                    cx.notify();
                }))
            });
        let effect_list = controls::group_box(
            "エフェクト候補",
            controls::list_box(self.theme).children(effect_items),
            self.theme,
        );
        let progress = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().flex_shrink_0().child("進捗"))
            .child(
                div()
                    .flex_1()
                    .child(controls::progress_bar(self.slider_value, self.theme)),
            )
            .child(
                div()
                    .w(px(38.))
                    .flex_shrink_0()
                    .text_right()
                    .child(format!("{:.0} %", self.slider_value * 100.)),
            );
        let action_button = controls::button("action-button", "実行", self.theme).on_click(
            cx.listener(|this, _, _, cx| {
                this.clicks += 1;
                cx.notify();
            }),
        );
        let palette_chip =
            color_resource(self.theme, "Button.Static.Background").unwrap_or(palette.button);
        let combo_box = self.format_dropdown(cx);
        let slider = controls::slider("sample-slider", self.slider_value, self.theme)
            .on_click(cx.listener(|this, _, _, cx| {
                this.slider_value = (this.slider_value + 0.1).fract();
                cx.notify();
            }))
            .on_drag((), |_, _, _, cx| cx.new(|_| SliderDragPreview))
            .on_drag_move(cx.listener(|this, event: &gpui::DragMoveEvent<()>, _, cx| {
                let inset = controls::SLIDER_THUMB_INSET;
                let width = f32::from(event.bounds.size.width) - 2.0 * inset;
                if width > 0.0 {
                    let offset = f32::from(event.event.position.x - event.bounds.left());
                    this.slider_value = ((offset - inset) / width).clamp(0.0, 1.0);
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                let step = match event.keystroke.key.as_str() {
                    "left" | "down" => -0.01,
                    "right" | "up" => 0.01,
                    "home" => -this.slider_value,
                    "end" => 1.0 - this.slider_value,
                    _ => return,
                };
                this.slider_value = (this.slider_value + step).clamp(0.0, 1.0);
                window.prevent_default();
                cx.stop_propagation();
                cx.notify();
            }));
        let expander = controls::expander_header(
            "sample-expander",
            "表示設定",
            self.expanded,
            true,
            self.theme,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.time_transition(if this.expanded {
                "close-display-settings"
            } else {
                "open-display-settings"
            });
            this.expanded = !this.expanded;
            cx.notify();
        }));
        let disabled_expander = controls::expander_header(
            "disabled-expander",
            "無効なグループ",
            false,
            false,
            self.theme,
        );

        let button_samples = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(controls::section_header("ボタン", self.theme))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(4.))
                    .child(action_button)
                    .child(controls::button("default-button", "通常", self.theme))
                    .child(controls::disabled_button("無効", self.theme))
                    .child(controls::button_with_state(
                        "selected-button",
                        "選択中",
                        self.theme,
                        ButtonState {
                            selected: true,
                            ..ButtonState::NORMAL
                        },
                    ))
                    .child(controls::button_with_state(
                        "focused-button",
                        "フォーカス",
                        self.theme,
                        ButtonState {
                            focused: true,
                            ..ButtonState::NORMAL
                        },
                    )),
            );
        let field_samples = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(controls::section_header("入力欄", self.theme))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().w(px(62.)).flex_shrink_0().child("名前"))
                    .child(self.clip_name.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .child(div().w(px(62.)).flex_shrink_0().child("出力形式"))
                    .child(combo_box),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().w(px(62.)).flex_shrink_0().child("音声形式"))
                    .child(controls::disabled_combo_box("AAC", self.theme).w(px(132.))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().w(px(62.)).flex_shrink_0().child("不透明度"))
                    .child(
                        div()
                            .w(px(38.))
                            .text_right()
                            .child(format!("{:.0} %", self.slider_value * 100.0)),
                    )
                    .child(slider),
            );

        div()
            .flex()
            .flex_wrap()
            .gap(px(16.))
            .p(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(280.))
                    .max_w(relative(1.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(field_samples)
                    .child(button_samples)
                    .child(progress)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .size(px(16.))
                                    .bg(palette_chip)
                                    .border_1()
                                    .border_color(palette.border),
                            )
                            .child("Button.Static.Background"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(245.))
                    .max_w(relative(1.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(expander)
                    .when(self.expanded, |this| {
                        let toggle = controls::toggle_button(
                            "sample-toggle",
                            "有効",
                            self.toggle_enabled,
                            self.theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_enabled = !this.toggle_enabled;
                            cx.notify();
                        }));
                        let check_box = controls::check_box(
                            "sample-check-box",
                            "表示する",
                            self.checked,
                            self.theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.checked = !this.checked;
                            cx.notify();
                        }));

                        this.child(
                            div()
                                .ml(px(19.))
                                .flex()
                                .flex_col()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap(px(8.))
                                        .child(toggle)
                                        .child(controls::toggle("無効", false, self.theme)),
                                )
                                .child(check_box)
                                .child(controls::check_box_with_state(
                                    "indeterminate-check-box",
                                    "混在",
                                    controls::CheckState::Indeterminate,
                                    true,
                                    self.theme,
                                ))
                                .child(controls::check_box_with_state(
                                    "disabled-check-box",
                                    "無効",
                                    controls::CheckState::Checked,
                                    false,
                                    self.theme,
                                )),
                        )
                    })
                    .child(disabled_expander)
                    .child(effect_list)
                    .child(div().flex().gap(px(8.)).children(radio_options)),
            )
    }
}

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let timing = self.pending_timing.take().map(|(operation, action)| {
            Rc::new(TransitionTiming {
                operation,
                action,
                render: Instant::now(),
                build_done: Cell::new(None),
                layout_done: Cell::new(None),
                prepaint_done: Cell::new(None),
            })
        });
        if self.show_inspector {
            self.prepare_numeric_inputs(cx);
        }
        let palette = self.theme.palette();
        let tabs = ThemeKind::ALL.into_iter().map(|theme| {
            controls::tab_item(
                (gpui::ElementId::from("theme"), theme.name()),
                theme.name(),
                self.theme == theme,
                self.theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.theme == theme {
                    return;
                }
                this.theme = theme;
                this.clip_name
                    .update(cx, |input, cx| input.set_theme(theme, cx));
                for input in this.numeric_inputs.iter().flatten().flatten() {
                    input.update(cx, |input, cx| input.set_theme(theme, cx));
                }
                cx.notify();
            }))
        });
        let theme = self.theme;
        let reset = controls::toolbar_button("reset", "リセット", self.theme)
            .on_click(cx.listener(|this, _, _, cx| {
                this.reset_samples(cx);
                cx.notify();
            }))
            .tooltip(move |_, cx| cx.new(|_| ResetHint(theme)).into());
        let mode = controls::toolbar_button(
            "toggle-inspector",
            if self.show_inspector {
                "コントロール一覧"
            } else {
                "プロパティ"
            },
            self.theme,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.time_transition(if this.show_inspector {
                "show-controls"
            } else {
                "show-inspector"
            });
            this.show_inspector = !this.show_inspector;
            this.highlighted_format = None;
            cx.notify();
        }));
        let tab_border = self
            .theme
            .color_resource("TabItem.Selected.Border")
            .unwrap_or(palette.border);
        let content = self
            .theme
            .color_resource("TabItem.Selected.Background")
            .unwrap_or(palette.window);
        let view = div()
            .id("gallery")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(palette.window)
            .text_color(palette.foreground)
            .font_family(self.font_family)
            .text_size(px(13.))
            .on_key_down(|event, window, cx| {
                if event.keystroke.key != "tab" {
                    return;
                }
                if event.keystroke.modifiers.shift {
                    window.focus_prev();
                } else {
                    window.focus_next();
                }
                window.prevent_default();
                cx.stop_propagation();
            })
            .children(timing.as_ref().map(TransitionTiming::start_marker))
            .child(
                controls::toolbar(self.theme)
                    .child(div().px(px(4.)).child("DynamicAero2 for GPUI"))
                    .child(controls::toolbar_separator(self.theme))
                    .child(mode)
                    .child(reset),
            )
            .child(
                div()
                    .flex()
                    .mt(px(8.))
                    .mx(px(8.))
                    .gap(px(1.))
                    .children(tabs),
            )
            .child(
                div()
                    .id(if self.show_inspector {
                        "inspector-content"
                    } else {
                        "controls-content"
                    })
                    .track_scroll(if self.show_inspector {
                        &self.inspector_scroll
                    } else {
                        &self.controls_scroll
                    })
                    .flex_1()
                    .min_h(px(0.))
                    .mx(px(8.))
                    .mb(px(8.))
                    .border_1()
                    .border_color(tab_border)
                    .bg(content)
                    .overflow_y_scroll()
                    .when(self.show_inspector, |panel| {
                        panel.child(self.inspector_panel(cx))
                    })
                    .when(!self.show_inspector, |panel| {
                        panel.child(self.control_samples(cx))
                    }),
            )
            .child(
                controls::status_bar(self.theme)
                    .child(format!("テーマ  {}", self.theme.name()))
                    .child(controls::toolbar_separator(self.theme))
                    .child(format!("実行回数  {}", self.clicks)),
            )
            .children(timing.as_ref().map(TransitionTiming::end_marker));
        if let Some(timing) = timing {
            timing.build_done.set(Some(Instant::now()));
        }
        view
    }
}

struct ResetHint(ThemeKind);

impl Render for ResetHint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        controls::tool_tip("サンプルの入力と選択を初期値に戻す", self.0)
    }
}

struct SliderDragPreview;

impl Render for SliderDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size(px(1.))
    }
}

fn main() {
    let initial_theme = std::env::var("DYNAMIC_AERO_THEME")
        .ok()
        .and_then(|name| {
            ThemeKind::ALL
                .into_iter()
                .find(|theme| theme.name().eq_ignore_ascii_case(&name))
        })
        .unwrap_or(ThemeKind::NormalColor);
    Application::new().run(move |cx: &mut App| {
        text_input::bind_keys(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(size(px(760.), px(435.)), cx)),
            app_id: Some("dynamic-aero2-control-gallery".into()),
            ..WindowOptions::default()
        };
        cx.open_window(options, |window, cx| {
            cx.new(|cx| {
                let gallery = Gallery::new(initial_theme, cx);
                if gallery.trace_timing {
                    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
                    eprintln!(
                        "[aero-timing] backend={} ui-font={}",
                        gpui::guess_compositor(),
                        gallery.font_family
                    );
                    if let Some(gpu) = window.gpu_specs() {
                        eprintln!(
                            "[aero-timing] GPU={} driver={} software={}",
                            gpu.device_name, gpu.driver_name, gpu.is_software_emulated,
                        );
                    }
                }
                gallery
            })
        })
        .expect("open DynamicAero2 control gallery");
    });
}
