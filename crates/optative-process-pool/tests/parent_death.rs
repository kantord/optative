#![cfg(target_os = "linux")]

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use optative_process_pool::{ProcessIdentity, ProcessSpec, ProcessSupervisor};

fn start_sleep() -> (ProcessSupervisor, u32) {
    let mut supervisor = ProcessSupervisor::new(mpsc::channel().0);
    let errors = supervisor.reconcile(vec![ProcessSpec {
        identity: ProcessIdentity {
            bin: "sleep".into(),
            key: "parent-death".into(),
        },
        args: vec!["60".into()],
        env: Default::default(),
        current_dir: None,
        props: None,
    }]);
    assert!(errors.is_empty());
    let pid = supervisor.iter().next().unwrap().1.child.id();
    (supervisor, pid)
}

/// A zombie counts as dead: whoever inherited it may not reap it.
fn is_running(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .is_ok_and(|stat| !stat.rsplit(')').next().unwrap().starts_with(" Z"))
}

/// Not a test: the program that `sigkilled_owner_takes_its_processes_with_it` kills.
#[test]
#[ignore = "helper"]
fn owner() {
    let (_supervisor, pid) = start_sleep();
    println!("\npid={pid}");
    thread::sleep(Duration::from_secs(30));
}

#[test]
fn sigkilled_owner_takes_its_processes_with_it() {
    let mut owner = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "owner", "--nocapture"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let pid: u32 = BufReader::new(owner.stdout.take().unwrap())
        .lines()
        .find_map(|line| line.unwrap().strip_prefix("pid=")?.parse().ok())
        .expect("owner should print the pid");
    assert!(is_running(pid));

    owner.kill().unwrap();
    owner.wait().unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    while is_running(pid) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
    }
    let survived = is_running(pid);
    if survived {
        let pid = nix::unistd::Pid::from_raw(pid as i32);
        let _ = nix::sys::signal::kill(pid, nix::sys::signal::Signal::SIGKILL);
    }
    assert!(!survived, "process outlived its owner");
}

#[test]
fn process_outlives_the_thread_that_started_it() {
    let (mut supervisor, pid) = thread::spawn(start_sleep).join().unwrap();
    thread::sleep(Duration::from_millis(300));
    assert!(is_running(pid));
    supervisor.shutdown_all();
}
