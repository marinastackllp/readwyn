//! The e-reader of a system without journeys: every part says so.

use std::path::Path;

use super::{Image, Wrong};
use crate::desktop::Desktop;
use crate::journey::Result;

const NO_EREADER: &str = "the journeys run on Linux and macOS: no e-reader on this system";

pub struct Ereader;

impl Ereader {
    pub fn prepare(_image: &Image) -> Result<Ereader> {
        Err(NO_EREADER.to_owned())
    }

    pub fn connect(&mut self, _desktop: &mut dyn Desktop) -> std::result::Result<String, Wrong> {
        Err(Wrong::Machine(NO_EREADER.to_owned()))
    }

    pub fn eject(&mut self) -> std::result::Result<String, Wrong> {
        Err(Wrong::Machine(NO_EREADER.to_owned()))
    }

    pub fn mount(&self) -> Result<Option<std::path::PathBuf>> {
        Err(NO_EREADER.to_owned())
    }

    pub fn read(
        &mut self,
        _read: &mut dyn FnMut(&Path) -> std::result::Result<String, Wrong>,
    ) -> std::result::Result<String, Wrong> {
        Err(Wrong::Machine(NO_EREADER.to_owned()))
    }
}

pub fn pull_out() -> Result<String> {
    Err(NO_EREADER.to_owned())
}

pub fn plug_back_script() -> Result<String> {
    Err(NO_EREADER.to_owned())
}

pub fn plug_back() -> Result<String> {
    Err(NO_EREADER.to_owned())
}
