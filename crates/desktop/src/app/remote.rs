use super::*;
use crate::packages::{
    bundle::Origin,
    store::{self, Release},
};
use details::{fact, heading};
use discover::sentence;
use gpui::Div;

/// What GitHub says about the repository a widget is from.
pub(super) enum Remote {
    Checking,
    Known(Box<Release>),
    Failed(SharedString),
}

impl Shell {
    /// Asks once for every widget, unless updates are turned off.
    pub(super) fn check_quietly(&mut self, cx: &mut Context<Self>) {
        let Some(Page::Stored(id)) = self.page.clone() else {
            return;
        };
        if self.tab == Tab::Installed
            && cx.global::<Desk>().config.updates
            && !self.remotes.contains_key(&id)
        {
            self.check(id, cx);
        }
    }

    fn check(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(origin) = self.item(&id).and_then(|item| item.origin.clone()) else {
            return;
        };
        if matches!(self.remotes.get(&id), Some(Remote::Checking)) {
            return;
        }
        self.remotes.insert(id.clone(), Remote::Checking);
        cx.notify();
        let widget = id.clone();
        let asking = cx
            .background_executor()
            .spawn(async move { store::release(&origin.repository, &widget) });
        cx.spawn(async move |this, cx| {
            let remote = match asking.await {
                Ok(release) => Remote::Known(release.into()),
                Err(error) => Remote::Failed(sentence(format!("{error:#}")).into()),
            };
            let _ = this.update(cx, |shell, cx| {
                shell.remotes.insert(id, remote);
                cx.notify();
            });
        })
        .detach();
    }

    /// The release to update to, if there is another one than what is installed.
    pub(super) fn update_for(&self, id: &str) -> Option<&Release> {
        let origin = self.item(id)?.origin.as_ref()?;
        match self.remotes.get(id)? {
            Remote::Known(release) if release.listing.origin() != *origin => Some(release),
            _ => None,
        }
    }

    pub(super) fn repository(
        &self,
        id: &str,
        origin: &Origin,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let remote = self.remotes.get(id);
        let update = self.update_for(id);
        let known = match remote {
            Some(Remote::Known(release)) => Some(release),
            _ => None,
        };
        let (state, color) = match (remote, update) {
            (_, Some(release)) if !release.listing.entry.version.is_empty() => (
                format!("Version {} is available", release.listing.entry.version).into(),
                colors.accent,
            ),
            (_, Some(_)) => ("There is an update".into(), colors.accent),
            (Some(Remote::Checking), _) => ("Looking for an update".into(), colors.quiet),
            (Some(Remote::Failed(reason)), _) => (reason.clone(), colors.danger),
            (Some(Remote::Known(_)), _) => ("Up to date".into(), colors.quiet),
            (None, _) => (SharedString::default(), colors.quiet),
        };
        let again = id.to_owned();
        let check = self
            .button("check", "Check for updates", colors.hover, colors.ink)
            .on_click(cx.listener(move |shell, _, _, cx| shell.check(again.clone(), cx)));
        let page = store::page(&origin.repository);
        let facts = known.map(|release| {
            let stars = release.listing.stars;
            [
                ("Stars", stars.to_string()),
                ("License", release.license.clone()),
                ("Latest release", release.date.clone()),
            ]
            .into_iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, value)| fact(name, value, colors))
            .collect::<Vec<_>>()
        });
        div()
            .mb(px(24.))
            .child(heading("Where it is from"))
            .child(
                div()
                    .mt(px(10.))
                    .mb(px(12.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().child(origin.repository.clone()))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .line_height(px(18.))
                                    .text_color(color)
                                    .child(state),
                            ),
                    )
                    .child(
                        self.button("code", "Look at the code", colors.hover, colors.ink)
                            .on_click(move |_, _, cx| cx.open_url(&page)),
                    )
                    .child(check),
            )
            .children(facts.into_iter().flatten())
    }
}
