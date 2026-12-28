//! The fonts and pictures a design brings along.

use super::*;

/// A font file, to draw letters as shapes.
pub(super) struct Face {
    family: String,
    weight: f32,
    italic: bool,
    bytes: Vec<u8>,
}

/// The files a design brings along.
#[derive(Default)]
pub struct Files {
    pub(super) images: PathBuf,
    faces: Vec<Face>,
}

impl Files {
    pub fn load(folder: &Path, cx: &App) -> anyhow::Result<Self> {
        let fonts = crate::tile::style::fonts(folder)?;
        let mut faces = Vec::new();
        for bytes in &fonts {
            let face = ttf_parser::Face::parse(bytes, 0)?;
            let family = |id| {
                let mut names = face.names().into_iter();
                names
                    .find(|name| name.name_id == id && name.is_unicode())?
                    .to_string()
            };
            faces.push(Face {
                family: family(ttf_parser::name_id::TYPOGRAPHIC_FAMILY)
                    .or_else(|| family(ttf_parser::name_id::FAMILY))
                    .unwrap_or_default(),
                weight: f32::from(face.weight().to_number()),
                italic: face.is_italic(),
                bytes: bytes.to_vec(),
            });
        }
        if !fonts.is_empty() {
            cx.text_system().add_fonts(fonts)?;
        }
        Ok(Self {
            images: folder.join("images"),
            faces,
        })
    }

    pub(super) fn face(&self, text: &Text) -> Option<ttf_parser::Face<'_>> {
        let face = self
            .faces
            .iter()
            .filter(|face| face.family == text.family)
            .min_by_key(|face| {
                let weight = (face.weight - text.weight).abs() as u32;
                (face.italic != text.italic, weight)
            })?;
        ttf_parser::Face::parse(&face.bytes, 0).ok()
    }
}
