// Take a look at the license at the top of the repository in the LICENSE file.

#[test]
fn test_serde_process_name() {
    let Ok(mut s) = crate::System::new() else {
        return;
    };
    s.refresh_processes_specifics(
        crate::ProcessesToUpdate::All,
        false,
        crate::ProcessRefreshKind::nothing(),
    );

    if s.processes().is_empty() {
        panic!("no processes?");
    }

    for p in s.processes().values() {
        let values = match serde_json::to_value(p) {
            Ok(serde_json::Value::Object(values)) => values,
            other => panic!("expected object, found `{other:?}`"),
        };
        match values.get("name") {
            Some(serde_json::Value::String(_)) => {}
            value => panic!("expected a string, found `{value:?}`"),
        }
    }
}

#[test]
#[cfg(feature = "network")]
fn test_serde_mac_address() {
    let m = crate::MacAddr([0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC]);

    let value = match serde_json::to_value(m) {
        Ok(serde_json::Value::String(value)) => value,
        other => panic!("expected string, found `{other:?}`"),
    };
    assert_eq!(value, "12:34:56:78:9a:bc");
}

#[test]
#[cfg(feature = "disk")]
fn test_serde_disk_file_system() {
    let mut disk = crate::Disk {
        inner: crate::DiskInner::default(),
    };
    disk.inner.file_system = "ZFS".into();

    let obj = match serde_json::to_value(disk) {
        Ok(serde_json::Value::Object(obj)) => obj,
        other => panic!("expected object, found `{other:?}`"),
    };
    assert_eq!(
        obj.get("file_system"),
        Some(&serde_json::Value::String("ZFS".to_string()))
    );
}

/// Verifies that `serde` serialization followed by deserialization yields the same data.
#[allow(dead_code)]
fn round_trip<T>(value: T)
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(&value)
        .unwrap_or_else(|e| panic!("failed to serialize `{value:?}`: {e}"));
    let back: T = serde_json::from_str(&json)
        .unwrap_or_else(|e| panic!("failed to deserialize `{value:?}` from `{json}`: {e}"));
    assert_eq!(back, value, "round-trip mismatch (JSON: `{json}`)");
}

#[test]
#[cfg(feature = "disk")]
fn test_serde_round_trip_disk_kind() {
    use crate::DiskKind;

    for kind in [
        DiskKind::HDD,
        DiskKind::SSD,
        DiskKind::External,
        DiskKind::Network,
        DiskKind::DiskImage,
        DiskKind::Unknown(-1),
        DiskKind::Unknown(0),
        DiskKind::Unknown(isize::MIN),
        DiskKind::Unknown(isize::MAX),
    ] {
        // This `match` makes the test fail to compile when the enum changes, forcing an
        // update.
        match kind {
            DiskKind::HDD
            | DiskKind::SSD
            | DiskKind::External
            | DiskKind::Network
            | DiskKind::DiskImage
            | DiskKind::Unknown(_) => {}
        }
        round_trip(kind);
    }
}

#[test]
#[cfg(feature = "system")]
fn test_serde_round_trip_signal() {
    use crate::Signal;

    for signal in [
        Signal::Hangup,
        Signal::Interrupt,
        Signal::Quit,
        Signal::Illegal,
        Signal::Trap,
        Signal::Abort,
        Signal::IOT,
        Signal::Bus,
        Signal::FloatingPointException,
        Signal::Kill,
        Signal::User1,
        Signal::Segv,
        Signal::User2,
        Signal::Pipe,
        Signal::Alarm,
        Signal::Term,
        Signal::Child,
        Signal::Continue,
        Signal::Stop,
        Signal::TSTP,
        Signal::TTIN,
        Signal::TTOU,
        Signal::Urgent,
        Signal::XCPU,
        Signal::XFSZ,
        Signal::VirtualAlarm,
        Signal::Profiling,
        Signal::Winch,
        Signal::IO,
        Signal::Poll,
        Signal::Power,
        Signal::Sys,
    ] {
        // This `match` makes the test fail to compile when the enum changes, forcing an
        // update.
        match signal {
            Signal::Hangup
            | Signal::Interrupt
            | Signal::Quit
            | Signal::Illegal
            | Signal::Trap
            | Signal::Abort
            | Signal::IOT
            | Signal::Bus
            | Signal::FloatingPointException
            | Signal::Kill
            | Signal::User1
            | Signal::Segv
            | Signal::User2
            | Signal::Pipe
            | Signal::Alarm
            | Signal::Term
            | Signal::Child
            | Signal::Continue
            | Signal::Stop
            | Signal::TSTP
            | Signal::TTIN
            | Signal::TTOU
            | Signal::Urgent
            | Signal::XCPU
            | Signal::XFSZ
            | Signal::VirtualAlarm
            | Signal::Profiling
            | Signal::Winch
            | Signal::IO
            | Signal::Poll
            | Signal::Power
            | Signal::Sys => {}
        }
        round_trip(signal);
    }
}

#[test]
#[cfg(feature = "system")]
fn test_serde_round_trip_process_status() {
    use crate::ProcessStatus;

    for status in [
        ProcessStatus::Idle,
        ProcessStatus::Run,
        ProcessStatus::Sleep,
        ProcessStatus::Stop,
        ProcessStatus::Zombie,
        ProcessStatus::Tracing,
        ProcessStatus::Dead,
        ProcessStatus::Wakekill,
        ProcessStatus::Waking,
        ProcessStatus::Parked,
        ProcessStatus::LockBlocked,
        ProcessStatus::UninterruptibleDiskSleep,
        ProcessStatus::Suspended,
        // Further cases are unnecessary; the variant can hold any integer.
        ProcessStatus::Unknown(42),
    ] {
        // This `match` makes the test fail to compile when the enum changes, forcing an
        // update.
        match status {
            ProcessStatus::Idle
            | ProcessStatus::Run
            | ProcessStatus::Sleep
            | ProcessStatus::Stop
            | ProcessStatus::Zombie
            | ProcessStatus::Tracing
            | ProcessStatus::Dead
            | ProcessStatus::Wakekill
            | ProcessStatus::Waking
            | ProcessStatus::Parked
            | ProcessStatus::LockBlocked
            | ProcessStatus::UninterruptibleDiskSleep
            | ProcessStatus::Suspended
            | ProcessStatus::Unknown(_) => {}
        }
        round_trip(status);
    }
}

#[test]
#[cfg(feature = "system")]
fn test_serde_round_trip_thread_kind() {
    use crate::ThreadKind;

    for kind in [ThreadKind::Kernel, ThreadKind::Userland] {
        // This `match` makes the test fail to compile when the enum changes, forcing an
        // update.
        match kind {
            ThreadKind::Kernel | ThreadKind::Userland => {}
        }
        round_trip(kind);
    }
}

#[test]
#[cfg(feature = "network")]
fn test_serde_round_trip_mac_addr() {
    round_trip(crate::MacAddr::UNSPECIFIED);
    round_trip(crate::MacAddr([0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC]));
    round_trip(crate::MacAddr([0xFF; 6]));
}

#[test]
#[cfg(feature = "network")]
fn test_serde_deserialize_invalid_mac_addr() {
    for input in [
        r#""""#,
        r#""12:34:56:78:9a""#,
        r#""12:34:56:78:9a:bc:de""#,
        r#""12:34:56:78:9a:zz""#,
        r#""123:34:56:78:9a:bc""#,
        "42",
    ] {
        assert!(
            serde_json::from_str::<crate::MacAddr>(input).is_err(),
            "`{input}` should not deserialize into a `MacAddr`",
        );
    }
}

#[test]
#[cfg(feature = "network")]
fn test_serde_round_trip_ip_network() {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    for (addr, prefix) in [
        (IpAddr::V4(Ipv4Addr::new(192, 168, 1, 10)), 24),
        (IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
        (IpAddr::V4(Ipv4Addr::BROADCAST), 32),
        (IpAddr::V6(Ipv6Addr::LOCALHOST), 128),
        (
            IpAddr::V6(Ipv6Addr::new(
                0xfe80, 0, 0, 0, 0x1234, 0x5678, 0x9abc, 0xdef0,
            )),
            64,
        ),
    ] {
        round_trip(crate::IpNetwork { addr, prefix });
    }
}
