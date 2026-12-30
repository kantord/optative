use std::sync::mpsc;
use std::time::Duration;

use optative_process_pool::{ProcessIdentity, ProcessSpec, ProcessSupervisor};

/// Runs `script` and returns the first `count` lines it writes to stdout.
fn stdout_lines(script: &str, count: usize) -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    let mut supervisor = ProcessSupervisor::new(tx);
    let errors = supervisor.reconcile(vec![ProcessSpec {
        identity: ProcessIdentity {
            bin: "/bin/sh".into(),
            key: "invalid-utf8".into(),
        },
        args: vec!["-c".into(), script.into()],
        env: Default::default(),
        current_dir: None,
        props: None,
    }]);
    assert!(errors.is_empty());
    (0..count)
        .map_while(|_| rx.recv_timeout(Duration::from_secs(5)).ok())
        .map(|item| item.line)
        .collect()
}

#[test]
fn invalid_utf8_on_stdout_does_not_stop_later_lines() {
    assert_eq!(
        stdout_lines(
            r"echo one; printf 'caf\351\r\n'; echo three; exec sleep 60",
            3
        ),
        ["one", "caf\u{FFFD}", "three"]
    );
}

#[test]
fn invalid_utf8_on_stderr_does_not_break_the_process() {
    // If the reader gives up, the pipe closes and the second write to stderr
    // kills the shell before it reaches stdout.
    assert_eq!(
        stdout_lines(
            r"printf 'caf\351\n' >&2; sleep 0.5; echo again >&2; echo alive; exec sleep 60",
            1
        ),
        ["alive"]
    );
}
