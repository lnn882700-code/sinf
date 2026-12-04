// Take a look at the license at the top of the repository in the LICENSE file.

cfg_select! {
    feature = "unknown-ci" => {
        pub(crate) mod unknown;
        pub(crate) use unknown as sys;
    }
    any(target_os = "linux", target_os = "android") => {
        pub(crate) mod linux;
        pub(crate) use linux as sys;
    }
    any(target_os = "macos", target_os = "ios") => {
        pub(crate) mod apple;
        pub(crate) use apple as sys;
    }
    target_os = "freebsd" => {
        pub(crate) mod freebsd;
        pub(crate) use freebsd as sys;
    }
    target_os = "netbsd" => {
        pub(crate) mod netbsd;
        pub(crate) use netbsd as sys;
    }
    windows => {
        pub(crate) mod windows;
        pub(crate) use windows as sys;
    }
    _ => {
        pub(crate) mod unknown;
        pub(crate) use unknown as sys;
    }
}

cfg_select! {
    all(
        not(feature = "unknown-ci"),
        any(
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "netbsd",
        ),
    ) => {
        pub(crate) mod unix;
    }
    _ => {}
}

cfg_select! {
    all(
        not(feature = "unknown-ci"),
        any(target_os = "freebsd", target_os = "netbsd"),
    ) => {
        pub(crate) mod bsd;
    }
    _ => {}
}
