#![deny(unsafe_code)]

#[cfg(not(unix))]
compile_error!("optative-process-pool currently only supports Unix targets");

mod owned_child;
mod process;
mod resource;
mod supervisor;

pub use owned_child::terminate_all;
pub use process::{
    ProcessIdentity, ProcessSource, ProcessState, SHUTDOWN_GRACE_PERIOD, SpawnError,
};
pub use resource::Resource;
pub use supervisor::{ProcessSpec, ProcessSupervisor};

use std::collections::HashSet;
use std::sync::mpsc;

use optative::reconcile::ReconcileErrors;
use optative::{OptativeSet, Reconcile};
use optative_derive::Ephemeral;

#[derive(Debug, PartialEq, Eq)]
pub enum StreamKind {
    Stdout,
    Stderr,
}

#[derive(Debug)]
pub struct StreamItem {
    pub key: ProcessIdentity,
    pub stream: StreamKind,
    pub line: String,
}

#[derive(Ephemeral)]
pub struct ProcessPool {
    #[reconciler(output = stream_tx)]
    inner: OptativeSet<ProcessSource>,
    stream_tx: mpsc::Sender<StreamItem>,
}

impl ProcessPool {
    pub fn new(stream_tx: mpsc::Sender<StreamItem>) -> Self {
        Self {
            inner: OptativeSet::new(),
            stream_tx,
        }
    }
    pub fn reconcile(
        &mut self,
        desired: Vec<ProcessSource>,
    ) -> ReconcileErrors<ProcessIdentity, SpawnError> {
        // Exits run one after another, so ask every leaving process to stop before
        // the first of them is waited for.
        let staying: HashSet<&ProcessIdentity> = desired.iter().map(|s| &s.identity).collect();
        for (identity, state) in self.inner.iter_mut() {
            if !staying.contains(identity) {
                state.request_stop();
            }
        }
        self.inner.reconcile(desired, &mut (), &mut self.stream_tx)
    }
    pub fn get(&self, identity: &ProcessIdentity) -> Option<&ProcessState> {
        self.inner.get(identity)
    }
    pub fn iter(&self) -> impl Iterator<Item = (&ProcessIdentity, &ProcessState)> {
        self.inner.iter()
    }
}
