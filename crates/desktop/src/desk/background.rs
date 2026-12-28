use std::{
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};

pub(crate) fn current() -> Option<(PathBuf, SystemTime)> {
    let path = crate::config::Config::load()
        .ok()
        .and_then(|config| config.wallpaper)
        .map(|path| plain(&path))
        .or_else(of_desktop)
        .or_else(of_program)?;
    let path = if path.is_dir() {
        std::fs::read_dir(path.join("contents/images"))
            .ok()?
            .flatten()
            .map(|entry| entry.path())
            .max()?
    } else if path.extension().is_some_and(|kind| kind == "xml") {
        /* GNOME's animated wallpapers are XML files that list a picture per
        time of day. */
        plain(between(
            &std::fs::read_to_string(&path).ok()?,
            "<file>",
            "</file>",
        )?)
    } else {
        path
    };
    let changed = path.metadata().ok()?.modified().ok()?;
    Some((path, changed))
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

fn config() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"))
}

/// Accepts `file://` addresses, quoted paths and paths starting with `~`.
fn plain(text: &str) -> PathBuf {
    let text = text.trim().trim_matches(['\'', '"']);
    if let Some(address) = text.strip_prefix("file://") {
        return PathBuf::from(decoded(address));
    }
    match text.strip_prefix("~/") {
        Some(rest) => home().join(rest),
        None => PathBuf::from(text),
    }
}

fn decoded(address: &str) -> String {
    let mut bytes = Vec::new();
    let mut rest = address.as_bytes();
    while let [first, tail @ ..] = rest {
        let code = tail
            .get(..2)
            .filter(|_| *first == b'%')
            .and_then(|code| std::str::from_utf8(code).ok())
            .and_then(|code| u8::from_str_radix(code, 16).ok());
        bytes.push(code.unwrap_or(*first));
        rest = if code.is_some() { &tail[2..] } else { tail };
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(start)?;
    Some(rest.split_once(end)?.0)
}

fn answer(program: &str, arguments: &[&str]) -> Option<String> {
    let output = Command::new(program).args(arguments).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    (output.status.success() && !text.trim().is_empty()).then_some(text)
}

fn setting(schema: &str, key: &str) -> Option<PathBuf> {
    let path = plain(&answer("gsettings", &["get", schema, key])?);
    path.is_absolute().then_some(path)
}

fn of_desktop() -> Option<PathBuf> {
    let desktops = std::env::var("XDG_CURRENT_DESKTOP").ok()?.to_lowercase();
    desktops.split(':').find_map(|desktop| match desktop {
        "kde" => {
            let settings = config().join("plasma-org.kde.plasma.desktop-appletsrc");
            plasma(&std::fs::read_to_string(settings).ok()?)
        }
        "gnome" | "ubuntu" | "unity" | "budgie" | "pantheon" => {
            let scheme = answer(
                "gsettings",
                &["get", "org.gnome.desktop.interface", "color-scheme"],
            );
            let key = if scheme.is_some_and(|scheme| scheme.contains("prefer-dark")) {
                "picture-uri-dark"
            } else {
                "picture-uri"
            };
            setting("org.gnome.desktop.background", key)
        }
        "cinnamon" | "x-cinnamon" => setting("org.cinnamon.desktop.background", "picture-uri"),
        "mate" => setting("org.mate.background", "picture-filename"),
        "xfce" => {
            let settings = config().join("xfce4/xfconf/xfce-perchannel-xml/xfce4-desktop.xml");
            xfce(&std::fs::read_to_string(settings).ok()?)
        }
        "cosmic" => {
            let settings = config().join("cosmic/com.system76.CosmicBackground/v1/all");
            cosmic(&std::fs::read_to_string(settings).ok()?)
        }
        _ => None,
    })
}

fn of_program() -> Option<PathBuf> {
    let running = |name: &str| arguments_of(name);
    if let Some(arguments) = running("swaybg") {
        return swaybg(&arguments);
    }
    for (daemon, program) in [("awww-daemon", "awww"), ("swww-daemon", "swww")] {
        if running(daemon).is_some() {
            return swww(&answer(program, &["query"])?);
        }
    }
    if running("hyprpaper").is_some() {
        let settings = config().join("hypr/hyprpaper.conf");
        return hyprpaper(&std::fs::read_to_string(settings).ok()?);
    }
    fehbg(&std::fs::read_to_string(home().join(".fehbg")).ok()?)
}

fn arguments_of(name: &str) -> Option<Vec<String>> {
    use std::os::unix::fs::MetadataExt;
    let user = Path::new("/proc/self").metadata().ok()?.uid();
    std::fs::read_dir("/proc")
        .ok()?
        .flatten()
        .find_map(|entry| {
            let folder = entry.path();
            let program = std::fs::read_to_string(folder.join("comm")).ok()?;
            if program.trim_end() != name || folder.metadata().ok()?.uid() != user {
                return None;
            }
            let line = std::fs::read(folder.join("cmdline")).ok()?;
            let parts = line.split(|&byte| byte == 0);
            Some(
                parts
                    .map(|part| String::from_utf8_lossy(part).into_owned())
                    .collect(),
            )
        })
}

fn plasma(text: &str) -> Option<PathBuf> {
    let mut wallpaper = false;
    text.lines()
        .find_map(|line| {
            if line.starts_with('[') {
                wallpaper = line.contains("[Wallpaper][org.kde.image]");
            }
            line.strip_prefix("Image=").filter(|_| wallpaper)
        })
        .map(plain)
}

fn xfce(text: &str) -> Option<PathBuf> {
    let (_, rest) = text.split_once("name=\"last-image\"")?;
    between(rest, "value=\"", "\"").map(plain)
}

fn cosmic(text: &str) -> Option<PathBuf> {
    between(text, "Path(\"", "\")").map(plain)
}

fn swaybg(arguments: &[String]) -> Option<PathBuf> {
    arguments.iter().enumerate().find_map(|(index, argument)| {
        match argument.strip_prefix("--image=") {
            Some(path) => Some(plain(path)),
            None if argument == "-i" || argument == "--image" => {
                arguments.get(index + 1).map(|path| plain(path))
            }
            None => None,
        }
    })
}

fn swww(text: &str) -> Option<PathBuf> {
    text.lines()
        .find_map(|line| line.split_once("image: "))
        .map(|(_, path)| plain(path))
}

fn hyprpaper(text: &str) -> Option<PathBuf> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        let path = match key.trim() {
            "path" => value,
            "wallpaper" => value.split_once(',')?.1,
            _ => return None,
        };
        // hyprpaper allows a fit mode before the path, as in `contain:/path`.
        let path = path.trim();
        let path = path.find(['/', '~']).map_or(path, |start| &path[start..]);
        Some(plain(path))
    })
}

fn fehbg(text: &str) -> Option<PathBuf> {
    let line = text.lines().find(|line| line.contains("feh "))?;
    line.split('\'')
        .find(|part| part.starts_with('/'))
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_desktop_is_understood() {
        let picture = Some(PathBuf::from("/a/b c.jpg"));
        let words = |text: &str| text.split('|').map(String::from).collect::<Vec<_>>();
        assert_eq!(
            plain("'file:///a/b%20c.jpg'\n"),
            PathBuf::from("/a/b c.jpg")
        );
        assert_eq!(plain("file:///100%.png"), PathBuf::from("/100%.png"));
        assert_eq!(
            plasma(
                "[Containments][1][General]\nImage=no\n[Containments][1][Wallpaper][org.kde.image][General]\nFillMode=2\nImage=/a/b c.jpg\n"
            ),
            picture
        );
        assert_eq!(
            xfce("<property name=\"last-image\" type=\"string\" value=\"/a/b c.jpg\"/>"),
            picture
        );
        assert_eq!(
            cosmic("(output: \"all\", source: Path(\"/a/b c.jpg\"),)"),
            picture
        );
        assert_eq!(swaybg(&words("swaybg|-m|fill|-i|/a/b c.jpg")), picture);
        assert_eq!(swaybg(&words("swaybg|--image=/a/b c.jpg")), picture);
        assert_eq!(swaybg(&words("swaybg|-c|#000000")), None);
        assert_eq!(
            swww("eDP-1: 1920x1080, scale: 1, currently displaying: image: /a/b c.jpg\n"),
            picture
        );
        assert_eq!(
            hyprpaper("preload = /x\nwallpaper = eDP-1,contain:/a/b c.jpg\n"),
            picture
        );
        assert_eq!(
            hyprpaper("wallpaper {\n  monitor =\n  path = /a/b c.jpg\n}\n"),
            picture
        );
        assert_eq!(
            fehbg("#!/bin/sh\nfeh --no-fehbg --bg-fill '/a/b c.jpg' \n"),
            picture
        );
    }
}
