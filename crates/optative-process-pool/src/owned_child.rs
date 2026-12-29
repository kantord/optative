//! Keeping processes from outliving the program that started them, for the ways a
//! program can end without driving `Lifecycle::exit`.
//!
//! On Linux the kernel sends each process SIGTERM when this program dies, whatever killed
//! it. That reaches the process itself but not its children. [`terminate_all`] reaches
//! whole process groups on every platform, but this program has to be alive to call it.

use std::collections::BTreeSet;
use std::io;
use std::process::{Child, Command, ExitStatus};
use std::sync::{Mutex, MutexGuard, PoisonError};

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;

/// The pid of every process not yet reaped. Each leads its own group, so its pid is also
/// the group's id. A pid leaves before it is reaped or under the same lock, because after
/// that it may belong to an unrelated process.
static GROUPS: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

fn groups() -> MutexGuard<'static, BTreeSet<u32>> {
    GROUPS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Sends SIGTERM to every process this crate has started in this program, and to their
/// process groups, without waiting for them to exit.
///
/// Callable from any thread, so it works where `ProcessSupervisor::shutdown_all` can't be
/// reached, such as a panic hook in a program built with `panic = "abort"`. It isn't
/// async-signal-safe, so don't call it from inside a signal handler. A supervisor that is
/// still being reconciled will restart what this stops.
pub fn terminate_all() {
    for &pid in groups().iter() {
        let _ = killpg(Pid::from_raw(pid as i32), Signal::SIGTERM);
    }
}

pub(crate) fn spawn(cmd: Command) -> io::Result<Child> {
    let child = spawn_tied_to_owner(cmd)?;
    groups().insert(child.id());
    Ok(child)
}

/// `Child::try_wait` for a child from [`spawn`].
pub(crate) fn try_wait(child: &mut Child) -> io::Result<Option<ExitStatus>> {
    let mut groups = groups();
    let status = child.try_wait()?;
    if status.is_some() {
        groups.remove(&child.id());
    }
    Ok(status)
}

/// SIGKILLs the group of a child from [`spawn`] and reaps the child.
pub(crate) fn kill(child: &mut Child) {
    groups().remove(&child.id());
    let _ = killpg(Pid::from_raw(child.id() as i32), Signal::SIGKILL);
    let _ = child.wait();
}

#[cfg(not(target_os = "linux"))]
fn spawn_tied_to_owner(mut cmd: Command) -> io::Result<Child> {
    cmd.spawn()
}

/// The kernel sends the signal when the *thread* that started the process ends, so every
/// process is started from one thread that lasts as long as the program.
#[cfg(target_os = "linux")]
fn spawn_tied_to_owner(mut cmd: Command) -> io::Result<Child> {
    use std::sync::{LazyLock, mpsc};

    type Job = (Command, mpsc::Sender<io::Result<Child>>);
    static SPAWNER: LazyLock<io::Result<mpsc::Sender<Job>>> = LazyLock::new(|| {
        let (job_tx, job_rx) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("process-spawner".into())
            .spawn(move || {
                for (mut cmd, result_tx) in job_rx {
                    let _ = result_tx.send(cmd.spawn());
                }
            })?;
        Ok(job_tx)
    });

    signal_on_owner_death(&mut cmd);
    let spawner = SPAWNER
        .as_ref()
        .map_err(|e| io::Error::new(e.kind(), e.to_string()))?;
    let (result_tx, result_rx) = mpsc::channel();
    spawner
        .send((cmd, result_tx))
        .map_err(|_| io::Error::other("process spawner thread is gone"))?;
    result_rx
        .recv()
        .map_err(|_| io::Error::other("process spawner thread is gone"))?
}

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
fn signal_on_owner_death(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;

    let owner = Pid::this();
    // SAFETY: the closure runs between fork and exec, where only async-signal-safe calls
    // are allowed. It makes two plain system calls and doesn't allocate.
    unsafe {
        cmd.pre_exec(move || {
            nix::sys::prctl::set_pdeathsig(Signal::SIGTERM)?;
            // The owner may have died before the line above took effect.
            if nix::unistd::getppid() != owner {
                return Err(nix::errno::Errno::ESRCH.into());
            }
            Ok(())
        });
    }
}
