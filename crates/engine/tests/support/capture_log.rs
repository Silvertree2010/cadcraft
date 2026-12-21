//! A capture logger shared by the tests that read what is logged: a process has one logger,
//! so each test installs this one (once) and takes the messages of its own module by target.

use std::sync::{Mutex, Once};

/// The messages logged, as `(module the record came from, text)`.
pub(crate) struct Capture(Mutex<Vec<(String, String)>>);

impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push((record.target().to_string(), record.args().to_string()));
    }
    fn flush(&self) {}
}

static CAPTURE: Capture = Capture(Mutex::new(Vec::new()));
static INSTALL: Once = Once::new();

/// The capture logger, installed once for the whole test process.
pub(crate) fn capture() -> &'static Capture {
    INSTALL.call_once(|| {
        let _ = log::set_logger(&CAPTURE);
        log::set_max_level(log::LevelFilter::Warn);
    });
    &CAPTURE
}

impl Capture {
    /// Take the messages logged from module `target`, so another test's messages stay its own.
    pub(crate) fn take(&self, target: &str) -> Vec<String> {
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let mut mine = Vec::new();
        all.retain(|(from, message)| {
            let other = from != target;
            if !other {
                mine.push(message.clone());
            }
            other
        });
        mine
    }
}
