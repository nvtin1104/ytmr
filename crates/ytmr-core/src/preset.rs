//! A playstyle: how the music sounds and what plays next.

use serde::{Deserialize, Serialize};

use crate::{
    model::Repeat,
    store::{Stored, limit, tidy_name},
};

pub const EQ_BANDS: [u32; 10] = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    pub mode: Mode,
    pub sound: Sound,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mode {
    /// `None` leaves the current setting alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shuffle: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    /// Keep playing similar songs when the queue ends.
    pub radio: bool,
    pub speed: f64,
    /// Fade out and back in between tracks.
    pub fade_ms: u32,
    /// Starts a sleep timer when the playstyle is chosen; zero is off.
    pub sleep_minutes: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sound {
    /// Gain in dB for each of [`EQ_BANDS`].
    pub eq: [f64; 10],
    /// Extra low shelf in dB.
    pub bass: f64,
    /// Even out loud and quiet parts.
    pub normalize: bool,
    /// Off: speed also shifts pitch (nightcore, slowed).
    pub keep_pitch: bool,
}

impl Default for Preset {
    fn default() -> Self {
        Self {
            name: "Mặc định".into(),
            mode: Mode::default(),
            sound: Sound::default(),
        }
    }
}

impl Default for Mode {
    fn default() -> Self {
        Self {
            shuffle: None,
            repeat: None,
            radio: true,
            speed: 1.0,
            fade_ms: 0,
            sleep_minutes: 0,
        }
    }
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            eq: [0.0; 10],
            bass: 0.0,
            normalize: false,
            keep_pitch: true,
        }
    }
}

const BUNDLED: [&str; 8] = [
    include_str!("../../../presets/default.toml"),
    include_str!("../../../presets/nightcore.toml"),
    include_str!("../../../presets/slowed.toml"),
    include_str!("../../../presets/warm.toml"),
    include_str!("../../../presets/tape.toml"),
    include_str!("../../../presets/bass.toml"),
    include_str!("../../../presets/vocals.toml"),
    include_str!("../../../presets/late-night.toml"),
];

impl Stored for Preset {
    fn name(&self) -> &str {
        &self.name
    }

    fn clamped(mut self) -> Self {
        self.name = tidy_name(&self.name);
        self.mode.speed = limit(self.mode.speed, 0.5, 2.0, 1.0);
        self.mode.fade_ms = self.mode.fade_ms.min(5000);
        self.mode.sleep_minutes = self.mode.sleep_minutes.min(600);
        self.sound.eq = self.sound.eq.map(|g| limit(g, -12.0, 12.0, 0.0));
        self.sound.bass = limit(self.sound.bass, 0.0, 12.0, 0.0);
        self
    }

    fn bundled() -> Vec<Self> {
        BUNDLED
            .iter()
            .map(|text| toml::from_str(text).expect("bundled playstyles are valid"))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_in_the_readme_is_valid() {
        let preset: Preset = toml::from_str(&crate::store::tests::example(0)).unwrap();
        assert_eq!(preset.mode.repeat, Some(Repeat::All));
        assert_eq!(preset.sound.eq[9], -3.0);
        assert_eq!(preset.clone().clamped(), preset);
    }

    #[test]
    fn bundled_ones_are_valid() {
        let all = Preset::bundled();
        assert_eq!(all[0], Preset::default());
        for preset in all {
            assert_eq!(preset.clone().clamped(), preset);
        }
    }
}
