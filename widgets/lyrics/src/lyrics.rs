use serde::{Deserialize, Serialize};

/// Recordings of the same song that differ more than this need other times.
const SAME_LENGTH: f32 = 2.5;
/// Seconds without singing that are worth a line of their own.
const LONG_BREAK: f32 = 6.;
/// Longer than anybody holds a word, in seconds.
const LONGEST_WORD: f32 = 6.;
const BREAK: &str = "♪";

#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Sync {
    Words,
    Lines,
    None,
}

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Line {
    pub text: String,
    #[serde(skip)]
    start: f32,
    #[serde(skip)]
    end: f32,
    /// When each word starts, and where it ends in the text.
    #[serde(skip)]
    words: Vec<(f32, usize)>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Lyrics {
    pub sync: Sync,
    pub lines: Vec<Line>,
}

/// An answer from LRCLIB.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    duration: Option<f32>,
    #[serde(default)]
    instrumental: bool,
    plain_lyrics: Option<String>,
    synced_lyrics: Option<String>,
    lyricsfile: Option<String>,
}

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    lines: Vec<FileLine>,
}

#[derive(Deserialize)]
struct FileLine {
    text: String,
    start_ms: f32,
    end_ms: Option<f32>,
    #[serde(default)]
    words: Vec<Word>,
}

#[derive(Deserialize)]
struct Word {
    text: String,
    start_ms: f32,
}

fn line(text: impl Into<String>, start: f32) -> Line {
    Line {
        text: text.into(),
        start,
        end: start,
        words: Vec::new(),
    }
}

fn words(file: &str) -> Option<Lyrics> {
    let file: File = serde_yaml_ng::from_str(file).ok()?;
    if file.lines.iter().all(|line| line.words.is_empty()) {
        return None;
    }
    let mut lines: Vec<Line> = Vec::new();
    let mut quiet_since = 0.;
    for read in file.lines {
        let start = read.start_ms / 1000.;
        if start - quiet_since > LONG_BREAK {
            lines.push(line(BREAK, quiet_since));
        }
        let mut next = line("", start);
        for word in &read.words {
            next.text.push_str(&word.text);
            next.words.push((word.start_ms / 1000., next.text.len()));
        }
        if next.words.is_empty() {
            next.text = read.text;
        }
        quiet_since = read.end_ms.map_or(start, |end| end / 1000.).max(start);
        next.end = quiet_since;
        lines.push(next);
    }
    Some(Lyrics {
        sync: Sync::Words,
        lines,
    })
}

fn seconds(stamp: &str) -> Option<f32> {
    let (minutes, seconds) = stamp.split_once(':')?;
    Some(minutes.parse::<u32>().ok()? as f32 * 60. + seconds.parse::<f32>().ok()?)
}

/// Lines like `[01:02.34] words`. A line that repeats has several times.
fn timed(text: &str) -> Option<Lyrics> {
    let mut lines = Vec::new();
    for read in text.lines() {
        let mut rest = read.trim();
        let mut starts = Vec::new();
        while let Some((stamp, after)) =
            rest.strip_prefix('[').and_then(|rest| rest.split_once(']'))
        {
            starts.extend(seconds(stamp));
            rest = after.trim_start();
        }
        let words = if rest.is_empty() { BREAK } else { rest };
        lines.extend(starts.into_iter().map(|start| line(words, start)));
    }
    lines.sort_by(|a, b| a.start.total_cmp(&b.start));
    lines.dedup_by(|next, last| next.text == BREAK && last.text == BREAK);
    lines
        .iter()
        .any(|line| line.text != BREAK)
        .then_some(Lyrics {
            sync: Sync::Lines,
            lines,
        })
}

fn plain(text: &str) -> Option<Lyrics> {
    let lines: Vec<_> = text
        .lines()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| line(text, 0.))
        .collect();
    (!lines.is_empty()).then_some(Lyrics {
        sync: Sync::None,
        lines,
    })
}

pub enum Found {
    Lyrics(Lyrics),
    Instrumental,
    Nothing,
}

/// The best there is, starting with what is preferred and going down from
/// there. Better than preferred is only taken when there is nothing else.
pub fn choose(entries: &[Entry], length: f32, prefer: Sync) -> Found {
    let away = |entry: &Entry| match entry.duration {
        Some(duration) if length > 0. => (duration - length).abs(),
        _ => 0.,
    };
    let mut entries: Vec<&Entry> = entries.iter().collect();
    entries.sort_by(|a, b| away(a).total_cmp(&away(b)));
    let same = || {
        let same = entries.iter().filter(|entry| away(entry) <= SAME_LENGTH);
        same.copied()
    };
    let find = |sync| match sync {
        Sync::Words => same().find_map(|entry| words(entry.lyricsfile.as_deref()?)),
        Sync::Lines => same().find_map(|entry| timed(entry.synced_lyrics.as_deref()?)),
        Sync::None => entries
            .iter()
            .find_map(|entry| plain(entry.plain_lyrics.as_deref()?)),
    };
    let order = match prefer {
        Sync::Words => [Sync::Words, Sync::Lines, Sync::None],
        Sync::Lines => [Sync::Lines, Sync::Words, Sync::None],
        Sync::None => [Sync::None, Sync::Lines, Sync::Words],
    };
    if same().next().is_some_and(|entry| entry.instrumental) {
        return Found::Instrumental;
    }
    match order.into_iter().find_map(find) {
        Some(lyrics) => Found::Lyrics(lyrics),
        None => Found::Nothing,
    }
}

impl Lyrics {
    /// The line that is sung at this time.
    pub fn line_at(&self, time: f32) -> Option<usize> {
        if self.sync == Sync::None {
            return None;
        }
        self.lines
            .partition_point(|line| line.start <= time)
            .checked_sub(1)
    }

    /// The next time that something changes.
    pub fn next_after(&self, time: f32) -> Option<f32> {
        if self.sync == Sync::None {
            return None;
        }
        let starts = self.lines.iter().flat_map(|line| {
            let words = line.words.iter().map(|(start, _)| *start);
            words.chain([line.start])
        });
        starts.filter(|start| *start > time).min_by(f32::total_cmp)
    }
}

/// How far a line has been sung, in bytes.
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize)]
pub struct Sung {
    pub until: usize,
    /// Where the word that is being sung ends, and how long it takes.
    pub word: usize,
    pub milliseconds: u32,
}

impl Line {
    pub fn sung(&self, time: f32) -> Sung {
        let whole = |until| Sung {
            until,
            word: until,
            milliseconds: 0,
        };
        if self.words.is_empty() {
            return whole(self.text.len());
        }
        let next = self.words.partition_point(|(start, _)| *start <= time);
        let Some(now) = next.checked_sub(1) else {
            return whole(0);
        };
        let (start, word) = self.words[now];
        let end = self.words.get(next).map_or(self.end, |(start, _)| *start);
        let length = (end - start).clamp(0.05, LONGEST_WORD);
        if time > start + length {
            return whole(word);
        }
        Sung {
            until: now.checked_sub(1).map_or(0, |last| self.words[last].1),
            word,
            milliseconds: (length * 1000.) as u32,
        }
    }
}

/// `Song (feat. Somebody) - Remastered 2011` is just `Song`.
pub fn shorter(title: &str) -> &str {
    let end = [" (", " [", " - "]
        .iter()
        .filter_map(|mark| title.find(mark))
        .min();
    end.map_or(title, |end| title[..end].trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "\
version: '1.0'
lines:
- text: I've been
  start_ms: 27100
  end_ms: 28000
  words:
  - text: 'I''ve '
    start_ms: 27100
  - text: been
    start_ms: 27500
- text: away
  start_ms: 28200
  end_ms: 29000
  words:
  - text: away
    start_ms: 28200
";

    fn entry(duration: f32) -> Entry {
        Entry {
            duration: Some(duration),
            instrumental: false,
            plain_lyrics: Some("One\n\nTwo".into()),
            synced_lyrics: None,
            lyricsfile: None,
        }
    }

    fn chosen(entries: &[Entry], prefer: Sync) -> Sync {
        match choose(entries, 200., prefer) {
            Found::Lyrics(lyrics) => lyrics.sync,
            _ => panic!("there are lyrics"),
        }
    }

    #[test]
    fn words_light_up_in_time() {
        let lyrics = words(FILE).unwrap();
        assert_eq!(lyrics.lines[0].text, BREAK);
        assert_eq!(lyrics.line_at(27.2), Some(1));
        let line = &lyrics.lines[1];
        let sung = line.sung(27.2);
        assert_eq!((sung.until, &line.text[..sung.word]), (0, "I've "));
        assert!((399..=400).contains(&sung.milliseconds));
        let sung = line.sung(27.6);
        assert_eq!((sung.until, sung.word), (5, line.text.len()));
        assert!((499..=500).contains(&sung.milliseconds));
        assert_eq!(line.sung(28.1).until, line.text.len());
        assert_eq!(lyrics.next_after(27.2), Some(27.5));
        assert_eq!(lyrics.next_after(60.), None);
    }

    #[test]
    fn repeated_lines_are_sorted() {
        let lyrics = timed("[ar:Somebody]\n[00:10.00][01:00.50] Again\n[00:20.00]").unwrap();
        let lines: Vec<_> = lyrics.lines.iter().map(|line| line.text.as_str()).collect();
        assert_eq!(lines, ["Again", BREAK, "Again"]);
        assert_eq!(lyrics.line_at(5.), None);
        assert_eq!(lyrics.line_at(61.), Some(2));
    }

    #[test]
    fn other_recordings_only_give_plain_lyrics() {
        let mut live = entry(260.);
        live.synced_lyrics = Some("[00:01.00] One".into());
        assert_eq!(chosen(std::slice::from_ref(&live), Sync::Words), Sync::None);
        let mut album = entry(201.);
        album.synced_lyrics.clone_from(&live.synced_lyrics);
        let mut entries = vec![live, album];
        assert_eq!(chosen(&entries, Sync::Words), Sync::Lines);
        entries[1].lyricsfile = Some(FILE.into());
        assert_eq!(chosen(&entries, Sync::Words), Sync::Words);
        assert_eq!(chosen(&entries, Sync::Lines), Sync::Lines);
        assert_eq!(chosen(&entries, Sync::None), Sync::None);
    }
}
