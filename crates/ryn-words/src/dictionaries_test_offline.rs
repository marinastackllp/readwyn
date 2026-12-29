use std::time::SystemTime;

use super::*;

pub fn job() -> Job {
    Job {
        stop: Arc::new(AtomicBool::new(false)),
        progress: Arc::new(Mutex::new(Progress {
            phase: Phase::Downloading {
                done: 0,
                total: None,
            },
            started: Instant::now(),
            from: 0,
        })),
    }
}

pub struct Plain {
    pub urls: Vec<String>,
    pub size: u64,
    pub partial: PathBuf,
    pub fails: Option<String>,
    pub installed: Arc<Mutex<Option<Vec<u8>>>>,
}

impl Plain {
    pub fn new(partial: &Path) -> Plain {
        Plain {
            urls: vec!["https://example.test/dictionary.bin".to_owned()],
            size: 32,
            partial: partial.to_owned(),
            fails: None,
            installed: Arc::default(),
        }
    }
}

impl Offline for Plain {
    fn urls(&self) -> Vec<String> {
        self.urls.clone()
    }

    fn download_size(&self) -> u64 {
        self.size
    }

    fn disk_size(&self) -> u64 {
        self.size
    }

    fn partial_path(&self) -> PathBuf {
        self.partial.clone()
    }

    fn installed_at(&self) -> Option<SystemTime> {
        self.installed
            .lock()
            .as_ref()
            .map(|_| SystemTime::UNIX_EPOCH)
    }

    fn install(&self, data: &mut dyn Read) -> Result<(), String> {
        let mut all = Vec::new();
        data.read_to_end(&mut all).map_err(|e| e.to_string())?;
        self.fails.clone().map_or(Ok(()), Err)?;
        *self.installed.lock() = Some(all);
        Ok(())
    }

    fn remove(&self) -> io::Result<()> {
        Ok(())
    }
}
