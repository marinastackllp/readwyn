use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{ApiResult, ErrorMark};
use ryn_client::Agent;
use ryn_server::{LibraryLock, ServerConfig};
use ryn_test_rules::waits::until_the_lock_is_free;

use crate::one_computer::Home;

fn home() -> Arc<Home> {
    Home::new(&ServerConfig {
        port: 0,
        opds_port: 0,
        ..ServerConfig::default()
    })
}

#[derive(Default)]
struct NeverAnswers {
    keeps_the_libraries_of: Option<PathBuf>,
    lock: Mutex<Option<LibraryLock>>,
}

impl Agent for NeverAnswers {
    fn register(&self) -> ApiResult<()> {
        if let Some(folder) = &self.keeps_the_libraries_of {
            *self.lock.lock().unwrap() = Some(until_the_lock_is_free(|| {
                LibraryLock::try_take(folder).unwrap()
            }));
        }
        Ok(())
    }

    fn unregister(&self) -> ApiResult<()> {
        Ok(())
    }

    fn time_to_start_or_stop(&self) -> Duration {
        Duration::from_millis(200)
    }
}

fn says_what_failed(home: &Home, agent: NeverAnswers) -> String {
    let client = home.client(home.server(), Arc::new(agent));
    let error = client.set_server_enabled(true).unwrap_err();
    assert_eq!(error.mark, Some(ErrorMark::SaysWhatFailed));
    error.message
}

#[test]
fn a_server_that_does_not_start_says_what_failed() {
    let home = home();
    let said = says_what_failed(&home, NeverAnswers::default());
    assert_eq!(said, ryn_text::text!("client-server-did-not-start"));
}

#[test]
fn a_server_that_does_not_stop_says_what_failed() {
    let home = home();
    let agent = NeverAnswers {
        keeps_the_libraries_of: Some(home.paths.app_support.clone()),
        ..NeverAnswers::default()
    };
    let said = says_what_failed(&home, agent);
    assert_eq!(said, ryn_text::text!("client-server-did-not-stop"));
}
