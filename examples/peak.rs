//! Runs a command and prints the wall time, processor time and peak memory of its whole process tree.
//! Windows only: a job object counts every child process, so a browser's helpers are included.
//! cargo run --release --example peak -- fussybowerbird check cover.html
#[cfg(windows)]
fn main() {
    use std::{ffi::c_void, mem::size_of_val, process::Command, ptr::null, time::Instant};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> *mut c_void;
        fn AssignProcessToJobObject(job: *mut c_void, process: *mut c_void) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
        fn QueryInformationJobObject(job: *mut c_void, class: i32, info: *mut c_void, len: u32, got: *mut u32) -> i32;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, rest) = args.split_first().expect("give a command to run");
    unsafe {
        let job = CreateJobObjectW(null(), null());
        assert!(AssignProcessToJobObject(job, GetCurrentProcess()) != 0, "could not join the job");
        let start = Instant::now();
        let status = Command::new(cmd).args(rest).status().expect("the command did not start");
        let wall = start.elapsed().as_secs_f64();
        // JOBOBJECT_EXTENDED_LIMIT_INFORMATION is 144 bytes; PeakJobMemoryUsed is the last field
        let mut limits = [0u64; 18];
        assert!(QueryInformationJobObject(job, 9, limits.as_mut_ptr().cast(), size_of_val(&limits) as u32, null::<u32>().cast_mut()) != 0);
        // JOBOBJECT_BASIC_ACCOUNTING_INFORMATION starts with user and kernel time in 100 ns units
        let mut used = [0u64; 6];
        assert!(QueryInformationJobObject(job, 1, used.as_mut_ptr().cast(), size_of_val(&used) as u32, null::<u32>().cast_mut()) != 0);
        eprintln!("{wall:.2} s wall, {:.2} s processor, {} MB peak memory ({status})", (used[0] + used[1]) as f64 / 1e7, limits[17] / 1_048_576);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows only; on Linux and macOS use /usr/bin/time, which does not add up child processes");
}
