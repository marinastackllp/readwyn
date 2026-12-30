use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_store::StepClock;
use ryn_test_rules::waits::until_the_lock_is_free;

use super::*;

pub fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

pub fn core(paths: &Paths) -> Arc<Core> {
    let services = Services {
        clock: clock(),
        secrets: Arc::new(MemorySecrets::default()),
        http: Arc::new(ryn_http::FakeHttp::new()),
        metadata_sources: Vec::new(),
        sync_services: Vec::new(),
        dictionaries: ryn_dict::Dictionaries::default(),
        speaker: Arc::new(ryn_speech::Silent),
    };
    Arc::new(Core::new(paths.clone(), services).unwrap())
}

pub fn server(core: &Arc<Core>, name: &str) -> Arc<Server> {
    let lock = until_the_lock_is_free(|| LibraryLock::try_take(&core.paths().app_support).unwrap());
    Server::with_lock(core.clone(), clock(), lock, name.into()).unwrap()
}

pub fn client(core: &Arc<Core>, secrets: Arc<dyn SecretStore>) -> Client {
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: "Mac A".into(),
    };
    let host = Host::InProcess(server(core, "Mac A"));
    Client::new(core.clone(), host, identity, secrets, Arc::new(NoAgent))
}

#[cfg(unix)]
pub fn superuser() -> bool {
    // SAFETY: geteuid has no preconditions.
    let uid = unsafe { libc::geteuid() };
    uid == 0
}
