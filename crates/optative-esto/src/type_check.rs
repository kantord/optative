//! `esto type-check` and the content mapper behind it.
//!
//! The type checker is [tsrs](https://github.com/oxc-project/tsrs), a Rust port of
//! the TypeScript compiler, linked in so that nothing has to be installed. It reads
//! `.op.mdx` files the way any TypeScript 7.1 does: the generated tsconfig names a
//! content mapper package ([`crate::types::MAPPER_PACKAGE`]) whose command is `esto
//! content-mapper`. The files `esto types` writes therefore work in `tsc` and in
//! editors too, as long as `esto` is on their `PATH`.

use std::io;
use std::path::Path;

use optative_script::content_mapper;
use tsrs_core::context::Context;
use tsrs_execute::{execute, sys, tsc};

/// Checking recurses deeply; this is the stack tsrs gives its own command thread.
const STACK_SIZE: usize = 512 << 20;

/// Type-checks the project at `tsconfig`, printing what it finds, and returns the
/// exit code `tsc` would.
pub fn type_check(tsconfig: &Path) -> io::Result<i32> {
    let args = vec![
        "--noEmit".to_string(),
        "--runExternalCode".to_string(),
        "--project".to_string(),
        tsconfig.to_string_lossy().into_owned(),
    ];
    let checker = std::thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(move || {
            let system: &'static sys::OsSys = Box::leak(Box::new(sys::new_system()));
            let result = execute::command_line(&Context::background(), system, args);
            tsc::System::flush(system);
            result.status as i32
        })?;
    checker
        .join()
        .map_err(|_| io::Error::other("the type checker crashed"))
}

/// Serves `.op.mdx` files to a TypeScript compiler over stdin/stdout.
pub fn serve_content_mapper() -> io::Result<()> {
    content_mapper::serve(
        "esto",
        |path, source| Ok(optative_script_mdx::lower::lower(source, path)?),
        io::stdin().lock(),
        io::stdout().lock(),
    )
}
