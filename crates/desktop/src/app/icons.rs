//! All built-in icons, to look through and to copy the names of.

use super::*;
use crate::ui::assets;
use gpui::{AnyElement, ClipboardItem, FontWeight, svg, uniform_list};
use trilith_icons::Weight;

const CELL: (f32, f32) = (112., 98.);

pub(super) struct Icons {
    search: Entity<TextInput>,
    weight: Weight,
    copied: Option<&'static str>,
    _following: Subscription,
}

fn constant(name: &str) -> String {
    format!("Icon::{}", name.replace('-', "_").to_uppercase())
}

/// The icons that have all words of `wanted` in their name or tags. Names that
/// start with them go first, then the other names.
fn find(wanted: &str) -> Vec<&'static str> {
    // Turkish keyboards have an i of their own.
    let wanted = wanted.replace('ı', "i").to_lowercase().replace('_', "-");
    let words: Vec<_> = wanted.split_whitespace().collect();
    let rank = |name: &str, tags: &str| {
        let all = |has: &dyn Fn(&str) -> bool| words.iter().all(|word| has(word));
        if all(&|word| name.starts_with(word) || name.contains(&format!("-{word}"))) {
            Some(0)
        } else if all(&|word| name.contains(word)) {
            Some(1)
        } else {
            all(&|word| name.contains(word) || tags.contains(word)).then_some(2)
        }
    };
    let mut found: Vec<_> = trilith_icons::tags()
        .filter_map(|(name, tags)| Some((rank(name, tags)?, name)))
        .collect();
    // Keeps the alphabet within a rank.
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, name)| name).collect()
}

impl Shell {
    pub(super) fn open_icons(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let search = cx.new(|cx| {
            let mut input = TextInput::new(cx);
            input.placeholder = "Search, for example rain".into();
            input.stays = true;
            input
        });
        search.read(cx).focus_handle(cx).focus(window, cx);
        self.icons = Some(Icons {
            _following: cx.observe(&search, |_, _, cx| cx.notify()),
            search,
            weight: Weight::Regular,
            copied: None,
        });
        cx.notify();
    }

    pub(super) fn gallery(
        &self,
        icons: &Icons,
        colors: Colors,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let found = Rc::new(find(icons.search.read(cx).text()));
        let count: SharedString = match found.len() {
            1 => "1 icon".into(),
            count => format!("{count} icons").into(),
        };
        let weights = Weight::ALL.map(|weight| {
            let on = weight == icons.weight;
            let mut name = weight.name().to_owned();
            name[..1].make_ascii_uppercase();
            self.button(
                weight.name(),
                name,
                if on {
                    colors.hover
                } else {
                    gpui::transparent_black()
                },
                if on { colors.ink } else { colors.quiet },
            )
            .on_click(cx.listener(move |shell, _, _, cx| {
                if let Some(icons) = &mut shell.icons {
                    icons.weight = weight;
                }
                cx.notify();
            }))
        });
        let room = f32::from(window.viewport_size().width) - 32. - 2. * 20.;
        let columns = ((room / CELL.0) as usize).max(1);
        let (weight, copied) = (icons.weight, icons.copied);
        let this = cx.weak_entity();
        let rows = uniform_list("icons", found.len().div_ceil(columns), move |rows, _, _| {
            rows.map(|row| {
                let names = found.iter().skip(row * columns).take(columns);
                let cells = names.map(|&name| {
                    let this = this.clone();
                    let on = copied == Some(name);
                    div()
                        .id(name)
                        .min_w_0()
                        .h(px(CELL.1))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(10.))
                        .px(px(6.))
                        .rounded(px(12.))
                        .hover(|style| style.bg(colors.hover))
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(constant(name)));
                            let _ = this.update(cx, |shell, cx| {
                                if let Some(icons) = &mut shell.icons {
                                    icons.copied = Some(name);
                                }
                                cx.notify();
                            });
                        })
                        .child(
                            svg()
                                .path(assets::icon(name, weight))
                                .size(px(32.))
                                .text_color(colors.ink),
                        )
                        .child(
                            div()
                                .max_w_full()
                                .truncate()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(if on { colors.accent } else { colors.quiet })
                                .child(if on { "Copied" } else { name }),
                        )
                });
                div()
                    .w_full()
                    .grid()
                    .grid_cols(columns as u16)
                    .children(cells)
            })
            .collect()
        });
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .px(px(20.))
                    .pb(px(12.))
                    .child(
                        div()
                            .w(px(300.))
                            .h(px(34.))
                            .flex()
                            .items_center()
                            .gap(px(9.))
                            .px(px(11.))
                            .rounded(px(9.))
                            .bg(colors.hover)
                            .child(ui::icon("magnifying-glass", 15., colors.quiet))
                            .child(icons.search.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .ml(px(10.))
                            .text_color(colors.quiet)
                            .child(count),
                    )
                    .children(weights),
            )
            .child(rows.flex_1().px(px(20.)).pb(px(12.)))
            .child(
                div()
                    .flex_none()
                    .px(px(28.))
                    .py(px(10.))
                    .border_t_1()
                    .border_color(colors.border)
                    .text_color(colors.quiet)
                    .font_weight(FontWeight::NORMAL)
                    .child(match copied {
                        Some(name) => format!("{} is copied.", constant(name)),
                        None => "Click an icon to copy its name. They are from Phosphor and GitHub, under the MIT License."
                            .into(),
                    }),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_found_by_what_they_show() {
        assert_eq!(find("cloud rain")[0], "cloud-rain");
        assert_eq!(find("CLOUD_RAIN")[0], "cloud-rain");
        assert_eq!(find("raın")[0], "cloud-rain");
        assert!(find("stormy").contains(&"cloud-lightning"));
        assert_eq!(find("").len(), trilith_icons::NAMES.len());
        assert_eq!(constant("cloud-rain"), "Icon::CLOUD_RAIN");
    }
}
