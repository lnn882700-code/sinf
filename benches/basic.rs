#![feature(test)]
// Required for `black_box`.
#![allow(clippy::unit_arg)]

extern crate test;

use std::hint::black_box;

#[cfg(feature = "system")]
#[bench]
fn bench_new(b: &mut test::Bencher) {
    b.iter(|| {
        let _ = black_box(sinf::system::System::new());
    });
}

#[cfg(feature = "system")]
#[bench]
fn bench_new_all(b: &mut test::Bencher) {
    b.iter(|| {
        let _ = black_box(sinf::system::System::new_all());
    });
}

#[cfg(feature = "system")]
#[bench]
fn bench_refresh_all(b: &mut test::Bencher) {
    let Ok(mut s) = sinf::system::System::new_all() else {
        return;
    };
    b.iter(move || {
        black_box(s.refresh_all());
    });
}

#[cfg(feature = "system")]
#[bench]
fn bench_refresh_processes(b: &mut test::Bencher) {
    let Ok(mut s) = sinf::system::System::new() else {
        return;
    };

    // Load the whole process list once first.
    s.refresh_processes(sinf::system::ProcessesToUpdate::All, true);
    b.iter(move || {
        black_box(s.refresh_processes(sinf::system::ProcessesToUpdate::All, true));
    });
}

#[cfg(feature = "system")]
#[bench]
fn bench_first_refresh_processes(b: &mut test::Bencher) {
    if sinf::system::System::new().is_err() {
        return;
    }
    b.iter(move || {
        let mut s = sinf::system::System::new().unwrap();
        black_box(s.refresh_processes(sinf::system::ProcessesToUpdate::All, true));
    });
}

#[cfg(feature = "system")]
#[bench]
fn bench_refresh_process(b: &mut test::Bencher) {
    let Ok(mut s) = sinf::system::System::new() else {
        return;
    };

    s.refresh_all();
    // Ensure that the process exists for at least as long as the benchmark runs.
    let pid = sinf::system::get_current_pid().expect("failed to get current pid");
    b.iter(move || {
        black_box(s.refresh_processes(sinf::system::ProcessesToUpdate::Some(&[pid]), true));
    });
}

#[bench]
fn bench_refresh_disk(b: &mut test::Bencher) {
    let Ok(mut disks) = sinf::disk::Disks::new_with_refreshed_list() else {
        return;
    };

    let disk = &mut disks[0];
    b.iter(move || {
        black_box(disk.refresh());
    });
}

#[bench]
fn bench_refresh_disks(b: &mut test::Bencher) {
    let Ok(mut disks) = sinf::disk::Disks::new_with_refreshed_list() else {
        return;
    };

    b.iter(move || {
        black_box(disks.refresh(true));
    });
}

#[cfg(feature = "network")]
#[bench]
fn bench_refresh_networks(b: &mut test::Bencher) {
    let Ok(mut n) = sinf::network::Networks::new_with_refreshed_list() else {
        return;
    };

    b.iter(move || {
        black_box(n.refresh(true));
    });
}

#[cfg(feature = "system")]
#[bench]
fn bench_refresh_memory(b: &mut test::Bencher) {
    let Ok(mut s) = sinf::system::System::new() else {
        return;
    };

    b.iter(move || {
        black_box(s.refresh_memory());
    });
}

#[cfg(feature = "system")]
#[bench]
fn bench_refresh_cpu_usage(b: &mut test::Bencher) {
    let Ok(mut s) = sinf::system::System::new() else {
        return;
    };

    s.refresh_cpu_usage();
    b.iter(move || {
        black_box(s.refresh_cpu_usage());
    });
}

#[cfg(feature = "component")]
#[bench]
fn bench_refresh_components(b: &mut test::Bencher) {
    let Ok(mut c) = sinf::component::Components::new_with_refreshed_list() else {
        return;
    };

    b.iter(move || {
        black_box(c.refresh(false));
    });
}

#[bench]
fn bench_refresh_users_list(b: &mut test::Bencher) {
    let Ok(mut users) = sinf::user::Users::new_with_refreshed_list() else {
        return;
    };

    b.iter(move || {
        black_box(users.refresh());
    });
}
