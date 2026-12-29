//! Alone in this file because `terminate_all` reaches every process in the test binary.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use optative_process_pool::{ProcessIdentity, ProcessSpec, ProcessSupervisor, terminate_all};

#[test]
fn terminate_all_reaches_every_supervisor_from_any_thread() {
    let (tx, rx) = mpsc::channel();
    let mut supervisors = [
        ProcessSupervisor::new(tx.clone()),
        ProcessSupervisor::new(tx),
    ];
    for supervisor in &mut supervisors {
        let errors = supervisor.reconcile(vec![ProcessSpec {
            identity: ProcessIdentity {
                bin: "/bin/sh".into(),
                key: "terminate-all".into(),
            },
            args: vec![
                "-c".into(),
                "trap 'echo stopped; exit' TERM; echo ready; sleep 60 & wait".into(),
            ],
            env: Default::default(),
            current_dir: None,
            props: None,
        }]);
        assert!(errors.is_empty());
    }
    let next_line = || {
        rx.recv_timeout(Duration::from_secs(5))
            .expect("process should have written a line")
            .line
    };
    assert_eq!([next_line(), next_line()], ["ready", "ready"]);

    thread::spawn(terminate_all).join().unwrap();

    assert_eq!([next_line(), next_line()], ["stopped", "stopped"]);
}
