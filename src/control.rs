use serde::{Deserialize, Serialize};
use std::{
    io,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    #[serde(rename = "desktop_to_laptop_preserving", alias = "desktop_to_laptop")]
    DesktopToLaptop,
    #[serde(rename = "laptop_to_desktop_preserving", alias = "laptop_to_desktop")]
    LaptopToDesktop,
    Automatic,
}

impl Mode {
    pub fn sends(self, source: &str) -> bool {
        match self {
            Self::DesktopToLaptop => source == crate::lan::PC,
            Self::LaptopToDesktop => source == crate::lan::LAPTOP,
            Self::Automatic => true,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Control {
    pub mode: Option<Mode>,
    pub job: u64,
    pub paused: bool,
    pub projects: bool,
    #[serde(default)]
    pub revision: u64,
}

#[derive(Serialize, Deserialize)]
pub enum Command {
    Start { mode: Mode, projects: bool },
    SetPaused(bool),
    Stop,
}

impl Control {
    pub fn change(&mut self, command: Command) {
        self.revision = self.revision.saturating_add(1);
        match command {
            Command::Start { mode, projects } => {
                self.mode = Some(mode);
                self.job = self.job.saturating_add(1);
                self.projects = projects;
                self.paused = false;
            }
            Command::SetPaused(paused) => self.paused = paused,
            Command::Stop => {
                self.mode = None;
                self.job = self.job.saturating_add(1);
                self.paused = false;
            }
        }
    }
}

#[derive(Default)]
pub struct Pause {
    paused: AtomicBool,
    stopped: AtomicBool,
}

#[derive(Debug)]
pub struct Stopped;
impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sync stopped")
    }
}
impl std::error::Error for Stopped {}

#[derive(Debug)]
pub struct Paused;
impl std::fmt::Display for Paused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sync paused")
    }
}
impl std::error::Error for Paused {}

impl Pause {
    pub fn set(&self, paused: bool) {
        self.paused.store(paused, Ordering::Release);
    }
    pub fn active(&self) -> bool {
        self.paused.load(Ordering::Acquire)
    }
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
    }
    fn stopped(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }
    pub fn wait(&self) -> anyhow::Result<()> {
        while self.active() && !self.stopped() {
            std::thread::sleep(Duration::from_millis(120));
        }
        anyhow::ensure!(!self.stopped(), Stopped);
        Ok(())
    }
    pub fn check_io(&self) -> io::Result<()> {
        if self.stopped() {
            Err(io::Error::other(Stopped))
        } else if self.active() {
            Err(io::Error::other(Paused))
        } else {
            Ok(())
        }
    }
}

pub fn interrupted(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        cause.is::<Paused>()
            || cause
                .downcast_ref::<io::Error>()
                .and_then(io::Error::get_ref)
                .is_some_and(|cause| cause.is::<Paused>())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_way_jobs_use_the_preserving_wire_mode() -> anyhow::Result<()> {
        for (mode, legacy, preserving) in [
            (
                Mode::DesktopToLaptop,
                "desktop_to_laptop",
                "desktop_to_laptop_preserving",
            ),
            (
                Mode::LaptopToDesktop,
                "laptop_to_desktop",
                "laptop_to_desktop_preserving",
            ),
        ] {
            assert_eq!(serde_json::to_value(mode)?, preserving);
            assert_eq!(serde_json::from_value::<Mode>(legacy.into())?, mode);
        }
        Ok(())
    }
}
