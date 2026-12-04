// Take a look at the license at the top of the repository in the LICENSE file.

use std::fmt;

use crate::ProcessStatus;

#[doc(hidden)]
impl From<u8> for ProcessStatus {
    fn from(status: u8) -> ProcessStatus {
        match status {
            b'R' => ProcessStatus::Run,
            b'S' => ProcessStatus::Sleep,
            b'I' => ProcessStatus::Idle,
            b'D' => ProcessStatus::UninterruptibleDiskSleep,
            b'Z' => ProcessStatus::Zombie,
            b'T' => ProcessStatus::Stop,
            b't' => ProcessStatus::Tracing,
            b'X' | b'x' => ProcessStatus::Dead,
            b'K' => ProcessStatus::Wakekill,
            b'W' => ProcessStatus::Waking,
            b'P' => ProcessStatus::Parked,
            x => ProcessStatus::Unknown(x as u32),
        }
    }
}

impl fmt::Display for ProcessStatus {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match *self {
            ProcessStatus::Idle => "Idle",
            ProcessStatus::Run => "Runnable",
            ProcessStatus::Sleep => "Sleeping",
            ProcessStatus::Stop => "Stopped",
            ProcessStatus::Zombie => "Zombie",
            ProcessStatus::Tracing => "Tracing",
            ProcessStatus::Dead => "Dead",
            ProcessStatus::Wakekill => "Wakekill",
            ProcessStatus::Waking => "Waking",
            ProcessStatus::Parked => "Parked",
            ProcessStatus::UninterruptibleDiskSleep => "UninterruptibleDiskSleep",
            _ => "Unknown",
        })
    }
}
