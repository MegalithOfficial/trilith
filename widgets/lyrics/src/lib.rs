mod lyrics;

use lyrics::{Entry, Found, Line, Lyrics, Sung, Sync, choose, shorter};
use std::time::Instant;
use trilith::prelude::*;

/// The longest nap, so that skipping ahead in the song is noticed.
const NAP: f32 = 0.3;

#[derive(Clone, Deserialize)]
enum Msg {
    /// Keeps the place in lyrics without times.
    Here(usize),
    #[serde(skip)]
    Answered(Song, Result<Vec<Entry>, String>),
    #[serde(skip)]
    Tick,
}

#[derive(Clone, PartialEq, Default)]
struct Song {
    title: String,
    artist: String,
    length: f32,
}

#[derive(Default)]
enum Words {
    #[default]
    Looking,
    Found(Lyrics),
    Instrumental,
    Nothing,
    Failed(String),
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
enum Background {
    Flow,
    Cover,
    Plain,
}

struct Singer {
    prefer: Sync,
    background: Background,
    cover: Option<u64>,
    colors: Vec<String>,
    at_once: bool,
    earlier: f32,
    song: Song,
    words: Words,
    /// Where the song was, and when that was.
    heard: Option<(f32, Instant)>,
    playing: bool,
    ticking: bool,
    here: Option<usize>,
}

#[derive(Serialize)]
struct Facts<'a, 'b> {
    title: &'a str,
    artist: &'a str,
    cover: Option<u64>,
    /// The main ones of the cover, the most striking first.
    colors: &'b [String],
    background: Background,
    playing: bool,
    /// Shown when there are no lines.
    note: String,
    sync: Sync,
    lines: &'b [Line],
    now: Option<usize>,
    /// How much of that line has been sung.
    sung: Sung,
}

async fn search(song: &Song, title: &str) -> Result<Vec<Entry>> {
    let query = |text: &str| -> String {
        let encode = |byte: u8| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        };
        text.bytes().map(encode).collect()
    };
    http::get(format!(
        "https://lrclib.net/api/search?track_name={}&artist_name={}",
        query(title),
        query(&song.artist)
    ))
    .send()
    .await
}

async fn look_up(song: Song, prefer: Sync) -> Msg {
    let look = async {
        let mut entries = search(&song, &song.title).await?;
        let title = shorter(&song.title);
        let done = |entries: &[Entry]| match choose(entries, song.length, prefer) {
            Found::Lyrics(lyrics) => lyrics.sync == prefer,
            Found::Instrumental => true,
            Found::Nothing => false,
        };
        if title != song.title && !done(&entries) {
            entries.extend(search(&song, title).await?);
        }
        anyhow::Ok(entries)
    };
    let found = look.await.map_err(|error| format!("{error:#}"));
    Msg::Answered(song, found)
}

impl Singer {
    fn time(&self) -> f32 {
        let Some((position, at)) = self.heard else {
            return 0.;
        };
        let since = if self.playing {
            at.elapsed().as_secs_f32()
        } else {
            0.
        };
        position + since + self.earlier
    }

    fn tick(&mut self, cx: &mut Cx<Msg>) {
        let Words::Found(lyrics) = &self.words else {
            return;
        };
        if !self.playing || self.ticking || lyrics.sync == Sync::None {
            return;
        }
        self.ticking = true;
        let time = self.time();
        let wait = lyrics
            .next_after(time)
            .map_or(NAP, |next| (next - time).min(NAP));
        cx.spawn(async move {
            trilith::sleep((wait * 1000.).ceil() as u32).await;
            Msg::Tick
        });
    }

    fn now(&self) -> Option<usize> {
        match &self.words {
            Words::Found(lyrics) => lyrics.line_at(self.time()).or(self.here),
            _ => None,
        }
    }

    fn sung(&self, line: &Line) -> Sung {
        let mut sung = line.sung(self.time());
        if self.at_once || !self.playing {
            sung.until = sung.word;
        }
        sung
    }

    fn note(&self) -> String {
        match &self.words {
            Words::Looking => "Looking for the lyrics".into(),
            Words::Found(_) => String::new(),
            Words::Instrumental => "This one has no words.".into(),
            Words::Nothing => "Nobody has written down the lyrics yet.".into(),
            Words::Failed(problem) => format!("Couldn't get the lyrics: {problem}"),
        }
    }

    fn timed(&self, lyrics: &Lyrics, size: Size) -> Part<Msg> {
        let letters = if size.is_wide() { 96 } else { 44 };
        // The space between lines counts too.
        let (rows, gap) = if size.is_tall() {
            (12.6, 0.4)
        } else {
            (6., 0.)
        };
        let now = self.now();
        let first = now.map_or(0, |now| {
            now.saturating_sub(if size.is_tall() { 2 } else { 1 })
        });
        let mut left: f32 = rows;
        let mut parts = Vec::new();
        for (index, line) in lyrics.lines.iter().enumerate().skip(first) {
            let needs = line.text.chars().count().div_ceil(letters).max(1) as f32 + gap;
            if needs > left {
                break;
            }
            left -= needs;
            let sung = if now == Some(index) {
                self.sung(line)
            } else {
                Sung::default()
            };
            parts.push(
                text(&line.text)
                    .light_up(sung.until, sung.word, sung.milliseconds)
                    .into_part(),
            );
        }
        let lines = column(parts);
        if size.is_tall() { lines } else { lines.tight() }
    }

    fn untimed(&self, lyrics: &Lyrics) -> Part<Msg> {
        let lines = lyrics.lines.iter().enumerate().map(|(index, line)| {
            item(&line.text)
                .dim_if(self.here.is_some_and(|here| here != index))
                .press(Msg::Here(index))
        });
        list(lines, "").into_part()
    }
}

impl Widget for Singer {
    type Data = Option<Track>;
    type Msg = Msg;

    fn new(settings: &Settings) -> Self {
        Self {
            prefer: match settings.text("prefer") {
                "Line by line" => Sync::Lines,
                "Not synced" => Sync::None,
                _ => Sync::Words,
            },
            background: match settings.text("background") {
                "Cover" => Background::Cover,
                "Plain" => Background::Plain,
                _ => Background::Flow,
            },
            cover: None,
            colors: Vec::new(),
            at_once: settings.toggle("at_once"),
            earlier: settings.number("earlier") as f32,
            song: Song::default(),
            words: Words::default(),
            heard: None,
            playing: false,
            ticking: false,
            here: None,
        }
    }

    fn data(&self) -> Source<Option<Track>> {
        media::now_playing()
    }

    fn follow(&mut self, track: &Option<Track>, cx: &mut Cx<Msg>) {
        let Some(track) = track else {
            self.playing = false;
            return;
        };
        self.heard = Some((track.position, Instant::now()));
        self.playing = track.playing;
        // The next cover takes a moment. Until then the old colours stay.
        if track.cover.is_some() && track.cover != self.cover {
            self.cover = track.cover;
            self.colors = track.cover.map(media::colors).unwrap_or_default();
        }
        let song = Song {
            title: track.title.clone(),
            artist: track.artist.clone(),
            length: track.length,
        };
        if song != self.song {
            self.song = song.clone();
            self.words = Words::Looking;
            self.here = None;
            cx.spawn(look_up(song, self.prefer));
        }
        self.tick(cx);
    }

    fn view(&self, track: &Option<Track>, size: Size) -> View<Msg> {
        let Some(track) = track else {
            return notice("Nothing is playing", "Start a song in any player.");
        };
        let Words::Found(lyrics) = &self.words else {
            return notice(&track.title, self.note());
        };
        let words = match lyrics.sync {
            Sync::None => self.untimed(lyrics),
            _ => self.timed(lyrics, size),
        };
        if !size.is_tall() {
            return words.into();
        }
        col![
            col![text(&track.title).label(), text(&track.artist).quiet()].tight(),
            words.grow(),
        ]
        .into()
    }

    fn facts(&self, track: &Option<Track>) -> impl Serialize {
        let track = track.as_ref()?;
        let (sync, lines) = match &self.words {
            Words::Found(lyrics) => (lyrics.sync, lyrics.lines.as_slice()),
            _ => (Sync::None, &[][..]),
        };
        let now = self.now();
        Some(Facts {
            title: &track.title,
            artist: &track.artist,
            cover: track.cover,
            colors: &self.colors,
            background: self.background,
            playing: track.playing,
            note: self.note(),
            sync,
            lines,
            now,
            sung: now.map_or_else(Sung::default, |now| self.sung(&lines[now])),
        })
    }

    fn act(&mut self, message: Msg, _: &Option<Track>, cx: &mut Cx<Msg>) {
        match message {
            Msg::Here(line) => {
                self.here = match &self.words {
                    Words::Found(lyrics) if line < lyrics.lines.len() => Some(line),
                    _ => None,
                };
            }
            Msg::Answered(song, _) if song != self.song => {}
            Msg::Answered(song, Ok(entries)) => {
                self.words = match choose(&entries, song.length, self.prefer) {
                    Found::Lyrics(lyrics) => Words::Found(lyrics),
                    Found::Instrumental => Words::Instrumental,
                    Found::Nothing => Words::Nothing,
                };
                self.tick(cx);
            }
            Msg::Answered(song, Err(problem)) => {
                self.words = Words::Failed(problem);
                let prefer = self.prefer;
                cx.spawn(async move {
                    trilith::sleep(20_000).await;
                    look_up(song, prefer).await
                });
            }
            Msg::Tick => {
                self.ticking = false;
                self.tick(cx);
            }
        }
    }
}

trilith::widget!(Singer);
