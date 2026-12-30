use super::*;
use crate::ui::icon;
use gpui::{AnyElement, Div, FontWeight, Hsla, Stateful};
use trilith_runtime::manifest::Declared;

/// Below this the controls of numbers and texts get a line of their own.
const NARROW: f32 = 340.;
/// How much of the width a selector may take next to its label.
const BESIDE: f32 = 0.55;
/// Around the text of a choice, if there is enough room.
const ROOMY: f32 = 24.;
const SETTLES: Duration = Duration::from_millis(400);

pub(super) struct Field {
    name: String,
    input: Entity<TextInput>,
}

/// What somebody types. The widget gets it when they stop, so it doesn't start
/// again with every letter.
pub(super) struct Typing {
    instance: String,
    name: String,
    value: Value,
    _done: Task<()>,
}

fn written(value: &Setting) -> String {
    match value {
        Setting::Text(text) => text.clone(),
        Setting::Number(number) => number.to_string(),
        Setting::Toggle(_) => String::new(),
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
    fn chosen_slot(&self, cx: &App) -> Option<Slot> {
        cx.global::<Desk>().slot(self.chosen.as_ref()?).cloned()
    }

    fn chosen_manifest(&self, cx: &App) -> Option<Arc<Manifest>> {
        let slot = self.chosen_slot(cx)?;
        Some(self.item(&slot.id)?.manifest.clone())
    }

    pub(super) fn make_fields(&self, cx: &mut Context<Self>) -> Vec<Field> {
        let Some(manifest) = self.chosen_manifest(cx) else {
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
        let Some(slot) = self.chosen_slot(cx) else {
            return;
        };
        for field in &self.fields {
            let input = field.input.read(cx);
            if input.focus_handle(cx).is_focused(window) {
                continue;
            }
            let Some(now) = self.setting(&slot, &field.name) else {
                continue;
            };
            let now = written(&now);
            if input.text() != now.trim() {
                field.input.update(cx, |input, cx| input.set_text(&now, cx));
            }
        }
    }

    fn setting(&self, slot: &Slot, name: &str) -> Option<Setting> {
        let manifest = &self.item(&slot.id)?.manifest;
        let typing = self.typing.as_ref();
        match typing.filter(|typing| typing.name == name && typing.instance == slot.instance) {
            Some(typing) => {
                let mut slot = slot.clone();
                slot.settings.insert(name.into(), typing.value.clone());
                looks::setting(manifest, &slot, name)
            }
            None => looks::setting(manifest, slot, name),
        }
    }

    fn typed(&mut self, name: &str, text: String, cx: &mut Context<Self>) {
        let (manifest, slot) = (self.chosen_manifest(cx), self.chosen_slot(cx));
        let declared = manifest.as_ref().and_then(|all| all.settings.get(name));
        let now = slot.and_then(|slot| self.setting(&slot, name));
        let (Some(declared), Some(now)) = (declared, now) else {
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
        if self
            .typing
            .as_ref()
            .is_some_and(|typing| typing.name != name)
        {
            self.settle(cx);
        }
        let Some(instance) = self.chosen.clone() else {
            return;
        };
        let done = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLES).await;
            let _ = this.update(cx, |shell, cx| shell.settle(cx));
        });
        self.typing = Some(Typing {
            instance,
            name: name.into(),
            value,
            _done: done,
        });
        cx.notify();
    }

    pub(super) fn settle(&mut self, cx: &mut Context<Self>) {
        if let Some(typing) = self.typing.take() {
            let Typing {
                instance,
                name,
                value,
                ..
            } = typing;
            self.edit_slot(&instance, None, cx, |slot| {
                slot.settings.insert(name, value);
            });
        }
    }

    fn set(&mut self, name: &str, value: Value, cx: &mut Context<Self>) {
        self.settle(cx);
        if let Some(instance) = self.chosen.clone() {
            self.edit_slot(&instance, None, cx, |slot| {
                slot.settings.insert(name.into(), value);
            });
        }
    }

    /// A field may have the focus, and then it doesn't follow by itself.
    fn write(&self, name: &str, setting: &Setting, cx: &mut Context<Self>) {
        if let Some(field) = self.fields.iter().find(|field| field.name == name) {
            let text = written(setting);
            field
                .input
                .update(cx, |input, cx| input.set_text(&text, cx));
        }
    }

    fn restore(&mut self, names: &[String], cx: &mut Context<Self>) {
        self.typing = None;
        let (Some(manifest), Some(instance)) = (self.chosen_manifest(cx), self.chosen.clone())
        else {
            return;
        };
        for name in names {
            if let Some(declared) = manifest.settings.get(name) {
                self.write(name, &Setting::from(&declared.default), cx);
            }
        }
        self.flipped = None;
        self.edit_slot(&instance, None, cx, |slot| {
            slot.settings.retain(|name, _| !names.contains(name));
        });
    }

    pub(super) fn settings(
        &mut self,
        slot: &Slot,
        manifest: &Manifest,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = self.colors;
        let mut changed = Vec::new();
        let mut rows = Vec::new();
        for (name, declared) in &manifest.settings {
            let Some(now) = self.setting(slot, name) else {
                continue;
            };
            if now != Setting::from(&declared.default) {
                changed.push(name.clone());
            }
            let row = self.setting_row(name, declared, now, width, window, cx);
            let first = rows.is_empty();
            rows.push(
                div()
                    .when(!first, |row| row.border_t_1().border_color(colors.border))
                    .child(row),
            );
        }
        let restore = (changed.len() > 1).then(|| {
            div().mt(px(14.)).flex().child(
                self.button("defaults", "Restore all defaults")
                    .on_click(cx.listener(move |shell, _, _, cx| shell.restore(&changed, cx))),
            )
        });
        div().child(div().children(rows)).children(restore)
    }

    fn setting_row(
        &mut self,
        name: &str,
        declared: &Declared,
        now: Setting,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = self.colors;
        let narrow = width < NARROW;
        let field = self.fields.iter().find(|field| field.name == name);
        let input = field.map(|field| field.input.clone());
        let is_changed = now != Setting::from(&declared.default);
        let is_number = matches!(now, Setting::Number(_));
        let problem = input
            .as_ref()
            .filter(|_| is_number)
            .and_then(|input| complaint(declared, input.read(cx).text()));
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
            .rounded(px(round::CONTROL))
            .when(is_changed, |back| {
                back.hover(|style| style.bg(colors.hover))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        cx.stop_propagation();
                        shell.restore(&names, cx);
                    }))
                    .child(icon("arrow-counter-clockwise", 15., colors.quiet))
            });
        let row = div()
            .min_h(px(if narrow { 46. } else { 56. }))
            .py(px(if narrow { 9. } else { 10. }))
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
                let choices = self.choices(name, declared, &written(&now), width, window, cx);
                row.flex_wrap().child(choices).into_any_element()
            }
            now => {
                let Some(input) = input else {
                    return row.into_any_element();
                };
                let focused = input.read(cx).focus_handle(cx).is_focused(window);
                let edge = match (&problem, focused) {
                    (Some(_), _) => colors.danger,
                    (_, true) => colors.quiet,
                    _ => gpui::transparent_black(),
                };
                let field = frame(edge, colors).child(input);
                match now {
                    Setting::Number(now) if narrow => row
                        .flex_wrap()
                        .child(self.number(name, declared, now, field, cx).w_full()),
                    Setting::Number(now) => row.child(self.number(name, declared, now, field, cx)),
                    _ if narrow => row.flex_wrap().child(field.w_full()),
                    _ => row.child(field.w(px(220.))),
                }
                .into_any_element()
            }
        }
    }

    /// As wide as the row, unless it fits next to the label.
    fn choices(
        &mut self,
        name: &str,
        declared: &Declared,
        now: &str,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let texts: Vec<SharedString> = declared.choices.iter().map(Into::into).collect();
        let widths = texts.iter().map(|text| nav::choice_width(text, window));
        let widths: Vec<_> = widths.collect();
        let (taken, count) = (widths.iter().sum::<f32>(), widths.len() as f32);
        let room = width - 2. * nav::BORDER;
        let is_beside = taken + count * ROOMY <= width * BESIDE;
        let around = if is_beside {
            ROOMY
        } else {
            (room - taken) / count
        };
        let places = match around < 2. * nav::CHOICE_PAD {
            true => nav::in_a_column(widths.len(), room),
            false => nav::in_a_row(widths.iter().map(|text| text + around)),
        };
        let at = declared.choices.iter().position(|choice| choice == now);
        let (setting, values) = (name.to_owned(), declared.choices.clone());
        let key = format!("choice {:?} {name}", self.chosen);
        self.selector(&key, &texts, &places, at, cx, move |shell, index, cx| {
            shell.set(&setting, Value::Text(values[index].clone()), cx);
        })
    }

    fn number(
        &self,
        name: &str,
        declared: &Declared,
        now: f64,
        field: Div,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = self.colors;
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
                .rounded(px(round::CONTROL))
                .bg(colors.hover)
                .when(is_possible, |button| {
                    button
                        .hover(|style| style.bg(colors.border))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.write(&name, &Setting::Number(next), cx);
                            shell.set(&name, Value::Number(next), cx);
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
                    .min_w(px(if declared.unit.is_empty() { 72. } else { 100. }))
                    .flex_1()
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
        .rounded(px(round::CONTROL))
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
