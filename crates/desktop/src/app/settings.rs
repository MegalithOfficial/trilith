use super::*;
use crate::ui::icon;
use gpui::{AnyElement, Div, FontWeight, Hsla, Stateful};
use std::collections::BTreeMap;
use trilith_runtime::manifest::Declared;

/// How many letters of choices fit next to a label.
const BESIDE: usize = 40;
const SETTLES: Duration = Duration::from_millis(400);

pub(super) struct Field {
    name: String,
    input: Entity<TextInput>,
}

/// The settings from before somebody began to type. The preview keeps them until
/// the typing stops, so it doesn't start again with every letter.
pub(super) struct Typing {
    pub(super) before: BTreeMap<String, Value>,
    _done: Task<()>,
}

fn written(value: &Setting) -> String {
    match value {
        Setting::Text(text) => text.clone(),
        Setting::Number(number) => number.to_string(),
        Setting::Toggle(_) => String::new(),
    }
}

fn value(setting: Setting) -> Value {
    match setting {
        Setting::Toggle(on) => Value::Toggle(on),
        Setting::Number(number) => Value::Number(number),
        Setting::Text(text) => Value::Text(text),
    }
}

/// What is wrong with a typed number.
fn complaint(declared: &Declared, text: &str) -> Option<String> {
    let number = text.replace(',', ".").parse::<f64>().ok();
    let Some(number) = number.filter(|number| number.is_finite()) else {
        return Some("This has to be a number.".into());
    };
    if let Some(min) = declared.min.filter(|min| number < *min) {
        return Some(format!("The lowest is {min}."));
    }
    let max = declared.max.filter(|max| number > *max)?;
    Some(format!("The highest is {max}."))
}

fn stepped(declared: &Declared, now: f64, up: bool) -> f64 {
    let step = declared.step.unwrap_or(1.);
    let next = if up { now + step } else { now - step };
    // 0.1 + 0.2 shouldn't show as 0.30000000000000004.
    declared.fit((next * 1e6).round() / 1e6)
}

impl Shell {
    pub(super) fn make_fields(&self, cx: &mut Context<Self>) -> Vec<Field> {
        let item = self.slot().and_then(|slot| self.item(&slot.id));
        let Some(manifest) = item.map(|item| item.manifest.clone()) else {
            return Vec::new();
        };
        let typed = manifest.settings.iter().filter(|(_, declared)| {
            declared.choices.is_empty()
                && !matches!(Setting::from(&declared.default), Setting::Toggle(_))
        });
        typed
            .map(|(name, _)| {
                let input = cx.new(TextInput::new);
                let (this, name_) = (cx.weak_entity(), name.clone());
                input.update(cx, |input, _| {
                    input.on_change = Some(Rc::new(move |text, cx| {
                        let _ = this.update(cx, |shell, cx| shell.typed(&name_, text, cx));
                    }));
                });
                Field {
                    name: name.clone(),
                    input,
                }
            })
            .collect()
    }

    /// Fields nobody is typing in show the value.
    pub(super) fn fill_fields(&self, window: &Window, cx: &mut Context<Self>) {
        for field in &self.fields {
            let input = field.input.read(cx);
            if input.focus_handle(cx).is_focused(window) {
                continue;
            }
            let Some(now) = self.setting(&field.name) else {
                continue;
            };
            let now = written(&now);
            if input.text() != now.trim() {
                field.input.update(cx, |input, cx| input.set_text(&now, cx));
            }
        }
    }

    fn setting(&self, name: &str) -> Option<Setting> {
        let slot = self.slot()?;
        looks::setting(&self.item(&slot.id)?.manifest, slot, name)
    }

    fn typed(&mut self, name: &str, text: String, cx: &mut Context<Self>) {
        let declared = self
            .slot()
            .and_then(|slot| self.item(&slot.id)?.manifest.settings.get(name));
        let (Some(declared), Some(now)) = (declared, self.setting(name)) else {
            return;
        };
        let value = match looks::typed(&now, text) {
            Some(Value::Number(number)) if number.is_finite() => {
                Value::Number(declared.fit(number))
            }
            Some(Value::Text(text)) => Value::Text(text),
            _ => {
                cx.notify();
                return;
            }
        };
        let before = match self.typing.take() {
            Some(typing) => typing.before,
            None => self
                .slot()
                .map(|slot| slot.settings.clone())
                .unwrap_or_default(),
        };
        let done = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLES).await;
            let _ = this.update(cx, |shell, cx| {
                shell.typing = None;
                cx.notify();
            });
        });
        self.typing = Some(Typing {
            before,
            _done: done,
        });
        self.set(name, value, cx);
    }

    fn set(&mut self, name: &str, value: Value, cx: &mut Context<Self>) {
        self.change(cx, |slot| {
            slot.settings.insert(name.into(), value);
        });
    }

    /// Sets it from outside of its field, which may have the focus.
    fn put(&mut self, name: &str, setting: Setting, cx: &mut Context<Self>) {
        if let Some(field) = self.fields.iter().find(|field| field.name == name) {
            let text = written(&setting);
            field
                .input
                .update(cx, |input, cx| input.set_text(&text, cx));
        }
        self.set(name, value(setting), cx);
    }

    fn restore(&mut self, names: &[String], cx: &mut Context<Self>) {
        let Some(manifest) = self
            .slot()
            .and_then(|slot| self.item(&slot.id))
            .map(|item| item.manifest.clone())
        else {
            return;
        };
        for name in names {
            if let Some(declared) = manifest.settings.get(name) {
                self.put(name, Setting::from(&declared.default), cx);
                self.change(cx, |slot| {
                    slot.settings.remove(name);
                });
            }
        }
        self.flipped = None;
    }

    pub(super) fn settings(
        &self,
        manifest: &Manifest,
        colors: Colors,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut changed = Vec::new();
        let mut rows = Vec::new();
        for (name, declared) in &manifest.settings {
            let Some(now) = self.setting(name) else {
                continue;
            };
            let is_changed = now != Setting::from(&declared.default);
            if is_changed {
                changed.push(name.clone());
            }
            let row = self.setting_row(name, declared, now, is_changed, colors, window, cx);
            let first = rows.is_empty();
            rows.push(
                div()
                    .when(!first, |row| row.border_t_1().border_color(colors.border))
                    .child(row),
            );
        }
        let restore = (changed.len() > 1).then(|| {
            div().mt(px(14.)).flex().child(
                self.button("defaults", "Restore all defaults", colors.hover, colors.ink)
                    .on_click(cx.listener(move |shell, _, _, cx| shell.restore(&changed, cx))),
            )
        });
        div()
            .max_w(px(960.))
            .child(
                div()
                    .rounded(px(12.))
                    .border_1()
                    .border_color(colors.border)
                    .children(rows),
            )
            .children(restore)
    }

    #[allow(clippy::too_many_arguments)]
    fn setting_row(
        &self,
        name: &str,
        declared: &Declared,
        now: Setting,
        is_changed: bool,
        colors: Colors,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let field = self.fields.iter().find(|field| field.name == name);
        let is_number = matches!(now, Setting::Number(_));
        let problem = field
            .filter(|_| is_number)
            .and_then(|field| complaint(declared, field.input.read(cx).text()));
        let letters: usize = declared
            .choices
            .iter()
            .map(|text| text.chars().count())
            .sum();
        let is_below = letters > BESIDE;

        let (note, note_color) = match problem.clone() {
            Some(problem) => (problem, colors.danger),
            None => (declared.note.clone(), colors.quiet),
        };
        let words = div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(declared.label.clone()),
            )
            .when(!note.is_empty(), |words| {
                words.child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(note_color)
                        .child(note),
                )
            });
        let names = [name.to_owned()];
        let back = div()
            .id(SharedString::from(format!("restore {name}")))
            .size(px(28.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .when(is_changed, |back| {
                back.hover(|style| style.bg(colors.hover))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        cx.stop_propagation();
                        shell.restore(&names, cx);
                    }))
                    .child(icon("arrow-counter-clockwise", 15., colors.quiet))
            });
        let row = div()
            .min_h(px(58.))
            .px(px(16.))
            .py(px(10.))
            .flex()
            .items_center()
            .gap(px(10.))
            .child(words)
            .child(back);

        match now {
            Setting::Toggle(on) => {
                let slides = self.flipped.as_deref() == Some(name);
                let name = name.to_owned();
                row.id(SharedString::from(format!("setting {name}")))
                    .child(ui::switch(&name, on, slides, colors))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.flipped = Some(name.clone());
                        shell.set(&name, Value::Toggle(!on), cx);
                    }))
                    .into_any_element()
            }
            _ if !declared.choices.is_empty() => {
                let choices = self.choices(name, declared, &written(&now), colors, cx);
                if is_below {
                    row.flex_wrap().child(choices.w_full()).into_any_element()
                } else {
                    row.child(choices.flex_none()).into_any_element()
                }
            }
            now => {
                let Some(field) = field else {
                    return row.into_any_element();
                };
                let focused = field.input.read(cx).focus_handle(cx).is_focused(window);
                let edge = match (&problem, focused) {
                    (Some(_), _) => colors.danger,
                    (_, true) => colors.accent,
                    _ => gpui::transparent_black(),
                };
                let field = frame(edge, colors).child(field.input.clone());
                match now {
                    Setting::Number(now) => {
                        row.child(self.number(name, declared, now, field, colors, cx))
                    }
                    _ => row.child(field.w(px(260.))),
                }
                .into_any_element()
            }
        }
    }

    fn choices(
        &self,
        name: &str,
        declared: &Declared,
        now: &str,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let choices = declared.choices.iter().map(|choice| {
            let (name, text) = (name.to_owned(), choice.clone());
            let on = choice == now;
            div()
                .id(SharedString::from(format!("{name} {choice}")))
                .h(px(30.))
                .flex()
                .items_center()
                .px(px(12.))
                .rounded(px(8.))
                .when(on, |choice| {
                    choice.bg(colors.accent).text_color(colors.on_accent)
                })
                .when(!on, |choice| {
                    choice
                        .hover(|style| style.bg(colors.hover))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.set(&name, Value::Text(text.clone()), cx);
                        }))
                })
                .child(choice.clone())
        });
        div()
            .flex()
            .flex_wrap()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(11.))
            .bg(colors.hover)
            .children(choices.collect::<Vec<_>>())
    }

    fn number(
        &self,
        name: &str,
        declared: &Declared,
        now: f64,
        field: Div,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let step = |up: bool| -> Stateful<Div> {
            let next = stepped(declared, now, up);
            let is_possible = next != now;
            let name = name.to_owned();
            let ink = colors.ink.opacity(if is_possible { 1. } else { 0.3 });
            div()
                .id(SharedString::from(format!("{name} {up}")))
                .size(px(34.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(9.))
                .bg(colors.hover)
                .when(is_possible, |button| {
                    button
                        .hover(|style| style.bg(colors.border))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.put(&name, Setting::Number(next), cx);
                        }))
                })
                .child(icon(if up { "plus" } else { "minus" }, 14., ink))
        };
        let (less, more) = (step(false), step(true));
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(less)
            .child(
                field
                    .w(px(if declared.unit.is_empty() { 72. } else { 100. }))
                    .gap(px(6.))
                    .when(!declared.unit.is_empty(), |field| {
                        field.child(
                            div()
                                .flex_none()
                                .text_color(colors.quiet)
                                .child(declared.unit.clone()),
                        )
                    }),
            )
            .child(more)
    }
}

fn frame(edge: Hsla, colors: Colors) -> Div {
    div()
        .h(px(34.))
        .flex_none()
        .flex()
        .items_center()
        .px(px(10.))
        .rounded(px(9.))
        .border_1()
        .border_color(edge)
        .bg(colors.hover)
        .overflow_hidden()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_in_their_range() {
        let manifest = Manifest::parse(
            "id='a'\nname='A'\nabout=''\nsizes=['2x2']\n\
             [settings.n]\nlabel='N'\ndefault=0.2\nmin=0\nmax=0.5\nstep=0.1\n",
        )
        .unwrap();
        let declared = &manifest.settings["n"];
        assert_eq!(stepped(declared, 0.2, true), 0.3);
        assert_eq!(stepped(declared, 0.5, true), 0.5);
        assert_eq!(stepped(declared, 0., false), 0.);
        assert_eq!(complaint(declared, "0,4"), None);
        for text in ["", "-", "-1", "0.6", "NaN"] {
            assert!(complaint(declared, text).is_some(), "{text}");
        }
    }
}
