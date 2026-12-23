#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sample {
    Play(String),
    Stop,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VoiceSample {
    playing: Option<String>,
}

impl VoiceSample {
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

    pub fn stop(&mut self) -> bool {
        self.playing.take().is_some()
    }

    pub fn ended(&mut self, voice: &str) {
        if self.plays(voice) {
            self.playing = None;
        }
    }
}
