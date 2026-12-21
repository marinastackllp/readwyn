//! Fault K: the app gets `SIGKILL`, as a crash or a power loss does.

use std::path::Path;

use super::{Injected, Injector};
use crate::desktop::Desktop;
use crate::wait::{POLL, STEP_LIMIT, until};

pub struct Kill;

impl Injector for Kill {
    fn inject(&mut self, desktop: &mut dyn Desktop, _written: Option<&Path>) -> Injected {
        desktop.kill()?;
        until(STEP_LIMIT, POLL, || {
            if desktop.running() {
                Err("the app still runs after SIGKILL".to_owned())
            } else {
                Ok(())
            }
        })?;
        Ok("killed".to_owned())
    }
}
