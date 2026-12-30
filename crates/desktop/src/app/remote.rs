use super::*;
use crate::packages::store::{self, Release};
use gpui::Hsla;

/// What GitHub says about the repository a widget is from.
pub(super) enum Remote {
    Checking,
    Known(Box<Release>),
    Failed(SharedString),
}

impl Shell {
    /// Asks for every widget, unless updates are turned off.
    pub(super) fn check_quietly(&mut self, cx: &mut Context<Self>) {
        if !cx.global::<Desk>().config.updates {
            return;
        }
        let ids: Vec<_> = self
            .items
            .iter()
            .map(|item| item.manifest.id.clone())
            .collect();
        for id in ids {
            self.check(id, false, cx);
        }
    }

    pub(super) fn check(&mut self, id: String, again: bool, cx: &mut Context<Self>) {
        if !again && self.remotes.contains_key(&id) {
            return;
        }
        let Some(origin) = self.item(&id).and_then(|item| item.origin.clone()) else {
            return;
        };
        if matches!(self.remotes.get(&id), Some(Remote::Checking)) {
            return;
        }
        self.remotes.insert(id.clone(), Remote::Checking);
        cx.notify();
        let widget = id.clone();
        let ask = move || store::release(&origin.repository, &widget);
        Self::in_background(cx, ask, |shell, release, _| {
            let remote = match release {
                Ok(release) => Remote::Known(release.into()),
                Err(error) => Remote::Failed(reason(&error)),
            };
            shell.remotes.insert(id, remote);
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

    pub(super) fn remote_state(&self, id: &str) -> Option<(SharedString, Hsla)> {
        let colors = self.colors;
        if let Some(release) = self.update_for(id) {
            let version = &release.listing.entry.version;
            let text = match version.is_empty() {
                true => "An update is ready".into(),
                false => format!("Version {version} is ready").into(),
            };
            return Some((text, colors.accent));
        }
        Some(match self.remotes.get(id)? {
            Remote::Checking => ("Looking for an update".into(), colors.quiet),
            Remote::Known(_) => ("Up to date".into(), colors.quiet),
            Remote::Failed(reason) => (reason.clone(), colors.danger),
        })
    }
}
