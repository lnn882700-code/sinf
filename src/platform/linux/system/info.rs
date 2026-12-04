// Take a look at the license at the top of the repository in the LICENSE file.

use crate::sys::utils::get_all_utf8_data;

use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::str::FromStr;

pub(super) fn read_table<F>(filename: &str, colsep: char, mut f: F)
where
    F: FnMut(&str, u64),
{
    if let Ok(content) = get_all_utf8_data(filename, 16_635) {
        content
            .split('\n')
            .flat_map(|line| {
                let mut split = line.split(colsep);
                let key = split.next()?;
                let value = split.next()?;
                let value0 = value.trim_start().split(' ').next()?;
                let value0_u64 = u64::from_str(value0).ok()?;
                Some((key, value0_u64))
            })
            .for_each(|(k, v)| f(k, v));
    }
}

#[derive(PartialEq, Eq)]
pub(super) enum InfoType {
    /// End-user friendly name:
    /// - Android: the device model
    /// - Linux: the distribution name
    Name,
    OsVersion,
    /// Machine-parseable distribution ID; see
    /// https://www.freedesktop.org/software/systemd/man/os-release.html#ID=
    DistributionID,
    /// Machine-parseable ID_LIKE of related distributions; see
    /// <https://www.freedesktop.org/software/systemd/man/latest/os-release.html#ID_LIKE=>
    DistributionIDLike,
}

#[cfg(not(target_os = "android"))]
pub(super) fn get_system_info_linux(
    info: InfoType,
    path: &Path,
    fallback_path: &Path,
) -> Option<String> {
    if let Ok(buf) = File::open(path).and_then(|mut f| {
        let mut buf = String::new();
        f.read_to_string(&mut buf)?;
        Ok(buf)
    }) {
        let info_str = match info {
            InfoType::Name => "NAME=",
            InfoType::OsVersion => "VERSION_ID=",
            InfoType::DistributionID => "ID=",
            InfoType::DistributionIDLike => "ID_LIKE=",
        };

        for line in buf.lines() {
            if let Some(stripped) = line.strip_prefix(info_str) {
                return Some(stripped.replace('"', ""));
            }
        }
    }

    // Fall back to `/etc/lsb-release` when VERSION_ID is absent. VERSION_ID is not required in
    // `/etc/os-release`, per https://www.linux.org/docs/man5/os-release.html. If this also fails,
    // return None.
    let buf = File::open(fallback_path)
        .and_then(|mut f| {
            let mut buf = String::new();
            f.read_to_string(&mut buf)?;
            Ok(buf)
        })
        .ok()?;

    let info_str = match info {
        InfoType::OsVersion => "DISTRIB_RELEASE=",
        InfoType::Name => "DISTRIB_ID=",
        InfoType::DistributionID => {
            // lsb-release is inconsistent with os-release and unsupported here.
            return None;
        }
        InfoType::DistributionIDLike => {
            // lsb-release does not support ID_LIKE.
            return None;
        }
    };
    for line in buf.lines() {
        if let Some(stripped) = line.strip_prefix(info_str) {
            return Some(stripped.replace('"', ""));
        }
    }
    None
}

/// Returns a system info value as a list of strings.
/// A missing value is treated as an empty list.
pub(super) fn system_info_as_list(sinf: Option<String>) -> Vec<String> {
    match sinf {
        Some(value) => value.split_ascii_whitespace().map(String::from).collect(),
        // For list fields, a missing field is equivalent to an empty list.
        None => Vec::new(),
    }
}

#[cfg(target_os = "android")]
pub(super) fn get_system_info_android(info: InfoType) -> Option<String> {
    // https://android.googlesource.com/platform/frameworks/base/+/refs/heads/master/core/java/android/os/Build.java#58
    let name: &'static [u8] = match info {
        InfoType::Name => b"ro.product.model\0",
        InfoType::OsVersion => b"ro.build.version.release\0",
        InfoType::DistributionID => {
            // Not supported.
            return None;
        }
        InfoType::DistributionIDLike => {
            // Not supported.
            return None;
        }
    };

    let mut value_buffer = vec![0u8; libc::PROP_VALUE_MAX as usize];
    unsafe {
        let len = libc::__system_property_get(
            name.as_ptr() as *const c_char,
            value_buffer.as_mut_ptr() as *mut c_char,
        );

        if len != 0 {
            if let Some(pos) = value_buffer.iter().position(|c| *c == 0) {
                value_buffer.resize(pos, 0);
            }
            String::from_utf8(value_buffer).ok()
        } else {
            None
        }
    }
}
