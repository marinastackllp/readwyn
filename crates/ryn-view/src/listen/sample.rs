use crate::asks::Asks;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sample {
    Play(u64),
    Stop,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VoiceSample {
    playing: Option<String>,
    runs: Asks,
}

impl VoiceSample {
    pub fn toggle(&mut self, voice: &str) -> Sample {
        if self.plays(voice) {
            self.playing = None;
            Sample::Stop
        } else {
            self.playing = Some(voice.to_owned());
            Sample::Play(self.runs.ask())
        }
    }

    pub fn plays(&self, voice: &str) -> bool {
        self.playing.as_deref() == Some(voice)
    }

    pub fn stop(&mut self) -> bool {
        self.playing.take().is_some()
    }

    pub fn ended(&mut self, run: u64) {
        if self.runs.is_latest(run) {
            self.playing = None;
        }
    }
}
