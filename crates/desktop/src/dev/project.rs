//! What is being worked on.

use super::*;
use crate::packages::bundle::{self, Kind};

/// What to show and where it comes from.
#[derive(Clone, Default)]
pub struct Project {
    /// Compiled and watched when it is source code, or else as installed.
    pub(super) widget: PathBuf,
    pub(super) design: Option<PathBuf>,
    pub(super) style: Option<PathBuf>,
    pub(super) style_id: String,
    pub(super) sizes: Vec<Size>,
    pub(super) set: Vec<(String, String)>,
}

pub(super) fn is_source(folder: &Path) -> bool {
    folder.join("Cargo.toml").exists()
}

impl Project {
    pub(super) fn parse(arguments: &[&str]) -> Result<Self> {
        let mut project = Self {
            style_id: "glass".into(),
            ..Self::default()
        };
        let mut widget = None;
        let mut arguments = arguments.iter();
        while let Some(&argument) = arguments.next() {
            let mut value = || {
                arguments
                    .next()
                    .copied()
                    .with_context(|| format!("{argument} needs a value"))
            };
            match argument {
                "--style" => project.style_id = value()?.into(),
                "--size" => {
                    let size = Size::try_from(value()?.to_owned()).map_err(anyhow::Error::msg)?;
                    project.sizes.push(size);
                }
                "--set" => {
                    let (name, value) = value()?
                        .split_once('=')
                        .context("--set looks like --set name=value")?;
                    project.set.push((name.into(), value.into()));
                }
                _ if argument.starts_with('-') => bail!("there is no option {argument}"),
                _ => {
                    let folder = Path::new(argument)
                        .canonicalize()
                        .with_context(|| format!("there is no folder {argument}"))?;
                    if folder.join("widget.toml").exists() {
                        widget = Some(folder);
                    } else if folder.join("design.toml").exists() {
                        project.design = Some(folder);
                    } else if folder.join("style.toml").exists() {
                        project.style = Some(folder);
                    } else {
                        bail!(
                            "{argument} has no widget.toml, design.toml or style.toml, so it \
                             isn't something Trilith can show"
                        );
                    }
                }
            }
        }
        project.widget = match (widget, &project.design) {
            (Some(widget), _) => widget,
            (None, Some(design)) => Self::widget_of(design)?,
            (None, None) => {
                bail!("a style needs a widget to show: trilith dev <style> <widget>")
            }
        };
        Ok(project)
    }

    /// The widget, design or style in `folder`. A style is shown on a widget
    /// that is installed.
    pub fn open(folder: &Path) -> Result<Self> {
        let folder = folder.to_str().context("the folder has an unusual name")?;
        if !Path::new(folder).join("style.toml").exists() {
            return Self::parse(&[folder]);
        }
        let widgets = crate::packages::widgets();
        let widget = widgets
            .iter()
            .find(|widget| widget.id == "system")
            .or(widgets.first())
            .context("a style needs an installed widget to be shown on")?;
        let widget = bundle::find(Kind::Widget, &widget.id, None);
        Self::parse(&[
            folder,
            widget
                .to_str()
                .context("the home folder has an unusual name")?,
        ])
    }

    pub fn folder(&self) -> &Path {
        let own = self.design.as_ref().or(self.style.as_ref());
        own.unwrap_or(&self.widget)
    }

    /// The widget a design draws: a folder around it, or an installed one.
    fn widget_of(design: &Path) -> Result<PathBuf> {
        let wanted = DesignManifest::read(&design.join("design.toml"))?.widget;
        let around = design.ancestors().skip(1).find(|folder| {
            let manifest = folder.join("widget.toml");
            manifest.exists() && Manifest::read(&manifest).is_ok_and(|widget| widget.id == wanted)
        });
        if let Some(folder) = around {
            return Ok(folder.into());
        }
        let installed = bundle::find(Kind::Widget, &wanted, None);
        if installed.join("widget.toml").exists() {
            return Ok(installed);
        }
        bail!(
            "this design is for the widget {wanted}, which isn't installed; name its folder too: \
             trilith dev <design> <widget>"
        )
    }
}
