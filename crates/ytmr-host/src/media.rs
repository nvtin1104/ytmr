//! The Windows media panel, lock screen and media keys.

use windows::{
    Foundation::{TimeSpan, TypedEventHandler, Uri},
    Media::{
        MediaPlaybackStatus, MediaPlaybackType, PlaybackPositionChangeRequestedEventArgs,
        SystemMediaTransportControls, SystemMediaTransportControlsButton as Button,
        SystemMediaTransportControlsButtonPressedEventArgs,
        SystemMediaTransportControlsTimelineProperties,
    },
    Storage::Streams::RandomAccessStreamReference,
    Win32::{Foundation::HWND, System::WinRT::ISystemMediaTransportControlsInterop},
    core::{HSTRING, factory},
};
use ytmr_core::{
    model::{PlayerState, Track},
    protocol::Command,
};

use crate::{Inbox, Input, Result};

pub struct MediaPanel {
    controls: SystemMediaTransportControls,
    track: Option<Track>,
}

impl MediaPanel {
    pub fn new(window: HWND, inbox: Inbox) -> Result<Self> {
        let interop =
            factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
        let controls: SystemMediaTransportControls = unsafe { interop.GetForWindow(window)? };
        controls.SetIsPlayEnabled(true)?;
        controls.SetIsPauseEnabled(true)?;
        controls.SetIsNextEnabled(true)?;
        controls.SetIsPreviousEnabled(true)?;
        controls.SetIsStopEnabled(true)?;

        let presses = inbox.clone();
        controls.ButtonPressed(&TypedEventHandler::<
            SystemMediaTransportControls,
            SystemMediaTransportControlsButtonPressedEventArgs,
        >::new(move |_, args| {
            let command = match args.ok()?.Button()? {
                Button::Play => Command::Resume,
                Button::Pause | Button::Stop => Command::Pause,
                Button::Next => Command::Next,
                Button::Previous => Command::Previous,
                _ => return Ok(()),
            };
            presses.send(Input::Local(command));
            Ok(())
        }))?;
        controls.PlaybackPositionChangeRequested(&TypedEventHandler::<
            SystemMediaTransportControls,
            PlaybackPositionChangeRequestedEventArgs,
        >::new(move |_, args| {
            let position = args.ok()?.RequestedPlaybackPosition()?.Duration as f64 / 1e7;
            inbox.send(Input::Local(Command::Seek { position }));
            Ok(())
        }))?;
        Ok(Self {
            controls,
            track: None,
        })
    }

    pub fn update(&mut self, state: &PlayerState) -> Result<()> {
        self.controls
            .SetPlaybackStatus(match (&state.track, state.playing) {
                (None, _) => MediaPlaybackStatus::Closed,
                (_, true) => MediaPlaybackStatus::Playing,
                (_, false) => MediaPlaybackStatus::Paused,
            })?;
        if self.track != state.track {
            self.controls.SetIsEnabled(state.track.is_some())?;
            if let Some(track) = &state.track {
                let updater = self.controls.DisplayUpdater()?;
                updater.ClearAll()?;
                updater.SetType(MediaPlaybackType::Music)?;
                let music = updater.MusicProperties()?;
                music.SetTitle(&HSTRING::from(&track.title))?;
                music.SetArtist(&HSTRING::from(&track.artist))?;
                if let Some(url) = &track.thumbnail
                    && let Ok(uri) = Uri::CreateUri(&HSTRING::from(url))
                {
                    updater.SetThumbnail(&RandomAccessStreamReference::CreateFromUri(&uri)?)?;
                }
                updater.Update()?;
            }
            self.track = state.track.clone();
        }

        let time = |seconds: f64| TimeSpan {
            Duration: (seconds.max(0.0) * 1e7) as i64,
        };
        let timeline = SystemMediaTransportControlsTimelineProperties::new()?;
        timeline.SetStartTime(time(0.0))?;
        timeline.SetMinSeekTime(time(0.0))?;
        timeline.SetEndTime(time(state.duration))?;
        timeline.SetMaxSeekTime(time(state.duration))?;
        timeline.SetPosition(time(state.position))?;
        self.controls.UpdateTimelineProperties(&timeline)?;
        Ok(())
    }
}
