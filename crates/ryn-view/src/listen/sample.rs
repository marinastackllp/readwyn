//! The sample of a voice that plays. Settings › Reading › Listen, the voice picker, and the
//! sheet "Create audiobook" each hold one.

/// What a click on the play button of a sample does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sample {
    Play(String),
    Stop,
}

/// The voice whose sample plays, if one plays.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VoiceSample {
    playing: Option<String>,
}

impl VoiceSample {
    /// A click on the play button of `voice`: its sample plays in place of another, or
    /// stops if it plays.
    pub fn toggle(&mut self, voice: &str) -> Sample {
        if self.plays(voice) {
            self.playing = None;
            Sample::Stop
        } else {
            self.playing = Some(voice.to_owned());
            Sample::Play(voice.to_owned())
        }
    }

    pub fn plays(&self, voice: &str) -> bool {
        self.playing.as_deref() == Some(voice)
    }

    /// The screen of the samples closes: true if a sample played, which the caller then
    /// stops.
    pub fn stop(&mut self) -> bool {
        self.playing.take().is_some()
    }

    /// The sample of `voice` ended. The end of an older sample does not end the new one.
    pub fn ended(&mut self, voice: &str) {
        if self.plays(voice) {
            self.playing = None;
        }
    }
}
