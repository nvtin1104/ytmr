//! What is playing, as both windows show it.

use std::time::Instant;

use slint::{Color, SharedString};
use ytmr_core::{
    language::{fill, texts},
    model::{Like, PlayerState, Repeat},
};

use crate::{App, clock, palette, pictures};

pub struct Player {
    pub state: PlayerState,
    /// When `state` was true; the position moves on from there.
    at: Instant,
    /// Main color of the cover.
    pub color: Option<Color>,
    cover: String,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            state: PlayerState::default(),
            at: Instant::now(),
            color: None,
            cover: String::new(),
        }
    }
}

impl Player {
    pub fn update(&mut self, app: &App, state: PlayerState) {
        self.state = state;
        self.at = Instant::now();
        let s = &self.state;
        app.set_ready(s.ready);
        if s.ready {
            app.set_signed_in(s.signed_in);
        }
        let track = s.track.clone().unwrap_or_default();
        let cover = track.thumbnail.unwrap_or_default();
        app.set_video_id(track.video_id.into());
        app.set_title(track.title.into());
        app.set_artist(track.artist.into());
        app.set_thumb(cover.as_str().into());
        app.set_playing(s.playing);
        app.set_ad(s.ad);
        app.set_volume(s.volume as f32);
        app.set_shuffle(s.shuffle);
        app.set_liked(s.like == Like::Like);
        app.set_repeat(match s.repeat {
            Repeat::None => 0,
            Repeat::All => 1,
            Repeat::One => 2,
        });
        self.show_position(app);
        if self.cover != cover {
            self.cover = cover;
            self.read_color();
        }
    }

    pub fn show_position(&self, app: &App) {
        let s = &self.state;
        let elapsed = self.at.elapsed().as_secs_f64();
        let mut position = s.position;
        if s.playing {
            position = (position + elapsed * s.rate).min(s.duration.max(position));
        }
        app.set_position(position as f32);
        app.set_duration(s.duration as f32);
        app.set_position_text(clock(position).into());
        app.set_duration_text(clock(s.duration).into());
        app.set_sleep_text(match s.sleep_in {
            Some(left) => {
                let left = (left as f64 - elapsed).max(0.0);
                fill(texts().sleeps_in, &clock(left)).into()
            }
            None => SharedString::new(),
        });
    }

    /// Shows the new position right away; the host confirms it shortly after.
    pub fn seek(&mut self, app: &App, position: f64) {
        self.state.position = position;
        self.at = Instant::now();
        self.show_position(app);
    }

    /// Finds the main color, if the cover has arrived. Call again when
    /// pictures did.
    pub fn read_color(&mut self) {
        // Small enough to be quick to look through.
        const SIZE: u32 = 48;
        if self.cover.is_empty() {
            self.color = None;
        } else if let Some(pixels) = pictures::get_exact(&self.cover, SIZE)
            .to_rgb8()
            .filter(|p| p.width() > 0)
        {
            self.color = palette::main_color(pixels.as_slice());
        }
        // Otherwise the old color stays until then.
    }

    /// Like status after pressing the heart, with the track it is for.
    pub fn toggled_like(&self) -> Option<(String, Like)> {
        let track = self.state.track.as_ref()?;
        let status = match self.state.like {
            Like::Like => Like::Indifferent,
            _ => Like::Like,
        };
        Some((track.video_id.clone(), status))
    }
}
