use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::{Parser, Subcommand};
use esto::run_file;
use esto::watch::{WatchTrigger, watch_file};

#[derive(Parser)]
#[command(
    name = "esto",
    about = "Run declarative .op.tsx/.op.jsx/.op.mdx/.eso.jsx reconciler scripts."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a reconciler script once: diff observed vs. desired state, call
    /// enter/update/exit for the delta.
    Run {
        /// Path to the .op.tsx/.op.jsx/.op.mdx/.eso.jsx script.
        file: String,
        /// Compute the diff and print it without calling enter/update/exit.
        #[arg(long)]
        dry_run: bool,
        /// Suppress the [enter]/[update]/[exit] log lines and the summary.
        #[arg(long)]
        quiet: bool,
        /// Cap total enter+update+exit dispatches at N; the rest are counted as
        /// "limited", not processed. Which N items get through isn't stable
        /// across runs — useful for "try this on one item first", not for
        /// picking a specific item.
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Re-run a script whenever a trigger fires.
    Watch {
        /// Path to the .op.tsx/.op.jsx/.op.mdx/.eso.jsx script.
        file: String,
        /// Trigger to re-run on: git-commit, inotify:<path>, or fs:<path>. Repeatable.
        #[arg(long = "on", value_parser = parse_trigger)]
        triggers: Vec<WatchTrigger>,
        /// Also re-run on a fixed interval (e.g. 5s, 100ms, 1m), independent of triggers.
        #[arg(long, value_parser = parse_duration)]
        every: Option<Duration>,
        /// Compute the diff and print it without calling enter/update/exit.
        #[arg(long)]
        dry_run: bool,
        /// Suppress the [enter]/[update]/[exit] log lines.
        #[arg(long)]
        quiet: bool,
        /// Cap total enter+update+exit dispatches at N per re-run; see `esto run
        /// --help` for details.
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Write what TypeScript needs to check scripts: esto.d.ts, tsconfig.esto.json,
    /// and the esto-content-mapper package that lets it read .op.mdx files.
    Types {
        #[arg(long, default_value = ".")]
        out: PathBuf,
    },
    /// Like `types`, but also type-checks the scripts. The TypeScript checker is
    /// built in, so none has to be installed.
    TypeCheck {
        #[arg(long, default_value = ".")]
        out: PathBuf,
    },
    /// Turns .op.mdx files into TypeScript for a compiler that starts this command
    /// as a content mapper and talks to it over stdin/stdout.
    #[command(hide = true)]
    ContentMapper,
}

fn parse_trigger(s: &str) -> Result<WatchTrigger, String> {
    if s == "git-commit" {
        Ok(WatchTrigger::GitCommit)
    } else if let Some(path) = s.strip_prefix("inotify:").or_else(|| s.strip_prefix("fs:")) {
        Ok(WatchTrigger::FsPath(PathBuf::from(path)))
    } else {
        Err(format!(
            "unknown trigger '{s}'; use inotify:<path>, fs:<path>, or git-commit"
        ))
    }
}

fn parse_duration(s: &str) -> Result<Duration, String> {
    if let Some(rest) = s.strip_suffix("ms") {
        rest.parse::<u64>()
            .map(Duration::from_millis)
            .map_err(|e| e.to_string())
    } else if let Some(rest) = s.strip_suffix('s') {
        rest.parse::<u64>()
            .map(Duration::from_secs)
            .map_err(|e| e.to_string())
    } else if let Some(rest) = s.strip_suffix('m') {
        rest.parse::<u64>()
            .map(|n| Duration::from_secs(n * 60))
            .map_err(|e| e.to_string())
    } else {
        Err(format!(
            "invalid duration '{s}'; expected e.g. '5s', '100ms', '1m'"
        ))
    }
}

fn write_or_exit(path: &Path, contents: impl AsRef<[u8]>) {
    if let Err(e) = std::fs::write(path, contents) {
        eprintln!("esto types: failed to write {}: {e}", path.display());
        std::process::exit(1);
    }
    eprintln!("esto types: wrote {}", path.display());
}

fn cmd_types(out: &Path, also_check: bool) {
    if let Err(e) = std::fs::create_dir_all(out) {
        eprintln!("esto types: could not create output directory: {e}");
        std::process::exit(1);
    }
    let dts_dest = out.join("esto.d.ts");
    write_or_exit(&dts_dest, esto::types::ESTO_DTS);
    let tsconfig_dest = out.join("tsconfig.esto.json");
    write_or_exit(&tsconfig_dest, esto::types::ESTO_TSCONFIG);

    let mapper_dir = out.join(esto::types::MAPPER_DIR);
    if let Err(e) = std::fs::create_dir_all(&mapper_dir) {
        eprintln!("esto types: could not create {}: {e}", mapper_dir.display());
        std::process::exit(1);
    }
    write_or_exit(
        &mapper_dir.join("package.json"),
        esto::types::MAPPER_PACKAGE,
    );

    if also_check {
        put_own_directory_on_path();
        match esto::type_check::type_check(&tsconfig_dest) {
            Ok(code) => std::process::exit(code),
            Err(e) => {
                eprintln!("esto type-check: {e}");
                std::process::exit(1);
            }
        }
    }
}

/// Makes the `esto` that the content mapper package names be this very binary, also
/// when it was not started from `PATH`.
fn put_own_directory_on_path() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let path = std::env::var_os("PATH").unwrap_or_default();
    let dirs = exe
        .parent()
        .map(Path::to_path_buf)
        .into_iter()
        .chain(std::env::split_paths(&path));
    if let Ok(path) = std::env::join_paths(dirs) {
        // SAFETY: called before the process starts any thread.
        unsafe { std::env::set_var("PATH", path) };
    }
}

fn main() {
    let cli = Cli::parse();
    // Logs go to stdout, which a content mapper must keep to its protocol.
    if !matches!(cli.command, Command::ContentMapper) {
        tracing_subscriber::fmt::init();
    }

    match cli.command {
        Command::Run {
            file,
            dry_run,
            quiet,
            limit,
        } => {
            if let Err(e) = run_file(&file, dry_run, quiet, limit) {
                eprintln!("esto run: {file}\n\n{e}");
                std::process::exit(1);
            }
        }
        Command::Watch {
            file,
            triggers,
            every,
            dry_run,
            quiet,
            limit,
        } => {
            if let Err(e) = watch_file(&file, triggers, every, dry_run, quiet, limit) {
                eprintln!("esto watch: {e}");
                std::process::exit(1);
            }
        }
        Command::Types { out } => cmd_types(&out, false),
        Command::TypeCheck { out } => cmd_types(&out, true),
        Command::ContentMapper => {
            if let Err(e) = esto::type_check::serve_content_mapper() {
                eprintln!("esto content-mapper: {e}");
                std::process::exit(1);
            }
        }
    }
}
