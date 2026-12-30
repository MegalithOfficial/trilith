use super::*;
use crate::packages::store::Listing;
use discover::Question;
use gpui::FontWeight;

/// Longer names aren't repeated on the button.
const SHORT: usize = 20;

/// What somebody wants to delete, while they are asked whether they are sure.
pub(super) enum Unwanted {
    Widget(String),
    Style(String),
    /// A design or style from Discover.
    Look(Box<Listing>),
}

impl Shell {
    pub(super) fn ask_to_delete(&mut self, unwanted: Unwanted, cx: &mut Context<Self>) {
        self.unwanted = Some(unwanted);
        cx.notify();
    }

    pub(super) fn are_you_sure(&self, unwanted: &Unwanted, cx: &mut Context<Self>) -> Question {
        let colors = self.colors;
        let (verb, what, name, lost) = match unwanted {
            Unwanted::Widget(id) => (
                "Uninstall",
                "widget",
                self.name_of(id),
                self.lost_with_widget(id, cx),
            ),
            Unwanted::Style(id) => (
                "Delete",
                "style",
                self.dress_name(id),
                format!("You lose everything you set in it.{}", worn(id, cx)),
            ),
            Unwanted::Look(listing) => {
                let entry = &listing.entry;
                let (what, worn) = match entry.kind {
                    Kind::Style => ("style", worn(&entry.id, cx)),
                    _ => ("design", String::new()),
                };
                let lost = format!("Widgets that use it go back to a look you have.{worn}");
                ("Uninstall", what, entry.name.clone(), lost)
            }
        };
        let title = format!(
            "Are you sure you want to {} the {what} “{name}”?",
            verb.to_lowercase()
        );
        let content = div().child(lost).child(
            div()
                .mt(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.danger)
                .child("This can't be undone."),
        );
        let label = match name.chars().count() > SHORT {
            true => verb.to_owned(),
            false => format!("{verb} {name}"),
        };
        let yes = ui::button("delete", label, colors.danger, colors.floor)
            .on_click(cx.listener(|shell, _, _, cx| shell.delete_unwanted(cx)));
        (title, content, vec![self.close("Keep it", cx), yes])
    }

    fn lost_with_widget(&self, id: &str, cx: &App) -> String {
        let mut slots = cx.global::<Desk>().config.widgets.iter();
        let placed = match slots.any(|slot| slot.id == id) {
            true => " It goes from your desktop too, with its settings.",
            false => "",
        };
        format!("The designs you have for it are deleted with it.{placed}")
    }

    fn delete_unwanted(&mut self, cx: &mut Context<Self>) {
        match self.unwanted.take() {
            Some(Unwanted::Widget(id)) => self.uninstall(&id, cx),
            Some(Unwanted::Style(id)) => self.delete_style(&id, cx),
            Some(Unwanted::Look(listing)) => self.remove_look(&listing, cx),
            None => {}
        }
        cx.notify();
    }
}

/// How many widgets of the desktop change without the style.
fn worn(style: &str, cx: &App) -> String {
    let config = &cx.global::<Desk>().config;
    let wearing = config.widgets.iter().filter(|slot| {
        let own = slot.style.as_ref().unwrap_or(&config.style);
        slot.design.is_none() && own == style
    });
    match wearing.count() {
        0 => String::new(),
        1 => " 1 widget on your desktop wears it now and will look different.".into(),
        count => format!(" {count} widgets on your desktop wear it now and will look different."),
    }
}
