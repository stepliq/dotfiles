mod completions;

use crate::domain::{AncMode, EqPreset, LatencyAction, QualityPref};
use crate::rpc::{HttpRpc, Rpc};
use crate::service::DeviceService;
use anyhow::{bail, Result};
use clap::{
    builder::styling::{AnsiColor, Effects, Styles},
    CommandFactory, Parser, Subcommand,
};
use clap_complete::Shell;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

fn styles() -> Styles {
    Styles::styled()
        .header(AnsiColor::Green.on_default() | Effects::BOLD)
        .usage(AnsiColor::Green.on_default() | Effects::BOLD)
        .literal(AnsiColor::Cyan.on_default() | Effects::BOLD)
        .placeholder(AnsiColor::Yellow.on_default())
}

#[derive(Debug, Parser)]
#[command(
    name = "ofb",
    version = env!("CARGO_PKG_VERSION"),
    about = "OpenFreebuds RPC helper — CLI + GUI",
    long_about = "Talk to a running OpenFreebuds instance over its local HTTP RPC.\n\n\
Examples:\n  \
  ofb battery\n  \
  ofb anc cancellation\n  \
  ofb eq hi_fi_live\n  \
  ofb quality connectivity\n  \
  ofb latency toggle\n  \
  ofb dual\n  \
  ofb watch 1\n  \
  ofb gui\n  \
  ofb next_mode\n  \
  ofb install-completions zsh",
    styles = styles(),
    propagate_version = true,
    arg_required_else_help = true,
    after_help = "Env:\n  OFB_RPC   RPC base URL (default http://127.0.0.1:19823)\n\nTip: `ofb install-completions zsh` enables tab suggestions."
)]
pub struct Cli {
    /// RPC base URL
    #[arg(long, env = "OFB_RPC", global = true, default_value = crate::DEFAULT_RPC)]
    pub rpc: String,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Pretty-print full device property JSON
    Status,
    /// Show battery level / charging
    Battery,
    /// Show or set ANC mode
    Anc {
        #[arg(value_enum)]
        mode: Option<AncMode>,
    },
    /// Show or set equalizer preset
    Eq {
        #[arg(value_enum)]
        preset: Option<EqPreset>,
    },
    /// Show or change low-latency mode
    Latency {
        #[arg(value_enum)]
        action: Option<LatencyAction>,
    },
    /// Show or set sound quality preference
    Quality {
        #[arg(value_enum)]
        value: Option<QualityPref>,
    },
    /// Dual-connect devices / who is playing
    Dual,
    /// Poll status line when values change
    Watch {
        #[arg(default_value_t = 2.0)]
        interval: f64,
    },
    /// List OpenFreebuds shortcuts
    #[command(visible_alias = "list")]
    Actions,
    /// Open the OpenFreebuds RPC help page in a browser
    Docs,
    /// Launch the control-panel GUI
    Gui,
    /// Print shell completions to stdout
    Completions {
        #[arg(value_enum, default_value_t = Shell::Zsh)]
        shell: Shell,
    },
    /// Install shell completion script into a common user path
    #[command(
        alias = "install-completitions",
        alias = "install-completion",
        visible_alias = "install-comp"
    )]
    InstallCompletions {
        /// Target shell (default: zsh)
        #[arg(value_enum, default_value_t = Shell::Zsh)]
        shell: Shell,
    },
    /// Invoke a raw OpenFreebuds shortcut by name
    #[command(external_subcommand)]
    Shortcut(Vec<String>),
}

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Completions { shell } => {
            completions::print(shell);
            return Ok(());
        }
        Commands::InstallCompletions { shell } => {
            return completions::install(shell);
        }
        Commands::Gui => return crate::gui::run(&cli.rpc),
        _ => {}
    }

    let svc = DeviceService::new(HttpRpc::new(&cli.rpc));
    let out = match cli.command {
        Commands::Status => svc.status_json()?,
        Commands::Battery => svc.show_battery()?,
        Commands::Anc { mode: None } => svc.show_anc()?,
        Commands::Anc { mode: Some(m) } => svc.set_anc(m)?,
        Commands::Eq { preset: None } => svc.show_eq()?,
        Commands::Eq { preset: Some(p) } => svc.set_eq(p)?,
        Commands::Quality { value: None } => svc.show_quality()?,
        Commands::Quality { value: Some(q) } => svc.set_quality(q)?,
        Commands::Latency { action: None } => svc.show_latency()?,
        Commands::Latency { action: Some(a) } => svc.set_latency(a)?,
        Commands::Dual => svc.show_dual()?,
        Commands::Watch { interval } => {
            if interval <= 0.0 {
                bail!("interval must be > 0");
            }
            let mut prev = String::new();
            loop {
                match svc.watch_line() {
                    Ok(line) if line != prev => {
                        let ts = chrono::Local::now().format("%H:%M:%S");
                        println!("{ts} {line}");
                        let _ = io::stdout().flush();
                        prev = line;
                    }
                    Ok(_) => {}
                    Err(e) => eprintln!("watch: {e:#}"),
                }
                thread::sleep(Duration::from_secs_f64(interval));
            }
        }
        Commands::Actions => svc.list_actions()?,
        Commands::Docs => {
            let url = format!("{}/", svc.rpc().base_url());
            let _ = svc.rpc().open_docs();
            url
        }
        Commands::Shortcut(args) => {
            let Some(name) = args.first() else {
                bail!("missing shortcut name");
            };
            if args.len() > 1 {
                bail!("unexpected args after shortcut `{name}`");
            }
            if let Some(hint) = suggest_builtin(name) {
                bail!("unknown command `{name}`\n\ndid you mean: ofb {hint}");
            }
            match svc.run_shortcut(name) {
                Ok(out) => out,
                Err(e) => bail!("unknown command/shortcut `{name}`: {e:#}"),
            }
        }
        Commands::Gui | Commands::Completions { .. } | Commands::InstallCompletions { .. } => {
            unreachable!()
        }
    };
    println!("{out}");
    Ok(())
}

pub(crate) fn command() -> clap::Command {
    Cli::command()
}

fn suggest_builtin(name: &str) -> Option<&'static str> {
    const KNOWN: &[(&str, &str)] = &[
        ("install-completions", "install-completions"),
        ("install-completitions", "install-completions"),
        ("install-completion", "install-completions"),
        ("install-comp", "install-completions"),
        ("completitions", "completions"),
        ("completion", "completions"),
        ("batteries", "battery"),
        ("latency-toggle", "latency toggle"),
        ("gui-app", "gui"),
    ];
    let needle = name.to_ascii_lowercase();
    KNOWN
        .iter()
        .find(|(typo, _)| *typo == needle)
        .map(|(_, hint)| *hint)
}
