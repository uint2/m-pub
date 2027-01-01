use cucumber::writer::{Basic, Normalize, Summarize};
use cucumber::{StatsWriter, World, given};
use tracing::level_filters::LevelFilter;
use tracing_subscriber::fmt::format::{self, Format};
use tracing_subscriber::prelude::*;

use core::mem;
use std::process::ExitCode;

use monoid::cucumber::Test;

#[given("init app")]
fn initialize_git_checkout_app(t: &mut Test) {
    use git_checkout4::{AppConfig, AppCtx};

    const CONFIG: AppConfig = AppConfig {
        enable_logging: false,
        log_level: log::LevelFilter::Trace,
        interactive: true,
    };

    let _ctx = t.sh("", || AppCtx::init(CONFIG)).unwrap();
}

type Summary = Summarize<Normalize<Test, Basic>>;

fn cucumber_tests(rt: tokio::runtime::Runtime, print_logs: bool) -> ExitCode {
    const LEVEL_FILTER: LevelFilter = LevelFilter::INFO;

    let rf = runfiles::Runfiles::create().unwrap();
    let gco4_dir = runfiles::rlocation!(rf, "khang-mono/git/checkout4").unwrap();
    let features_dir = gco4_dir.join("tests/features");

    let t = Test::cucumber().fail_fast();

    // Initialize logging.
    let t = match print_logs {
        true => t.configure_and_init_tracing(
            format::DefaultFields::new(),
            Format::default().without_time().with_target(false),
            |layer| tracing_subscriber::registry().with(LEVEL_FILTER.and_then(layer)),
        ),
        false => t,
    };

    // The [before] hook.
    let t = t.before(move |feature, _rule, scenario, world| {
        let fpr = monoid::fpr::hex(8);
        tracing::info!(
            "----------------------------------------
 -----
 Feature:  {}
 Scenario: {}
 Test ID:  {fpr}
 -----",
            feature.name,
            scenario.name
        );
        _ = mem::replace(world, Test::new(fpr));
        monoid::env::prepend_path(gco4_dir.as_path());
        Box::pin(async {})
    });

    // The [after] hook.
    let t = t.after(|_feature, _rule, _scenario, _ev, world| {
        Box::pin(async {
            if let Some(t) = world {
                t.cleanup().await;
            }
        })
    });

    // Run using tokio.
    let summary = rt.block_on(t.run(features_dir));
    summarize(summary)
}

fn summarize(s: Summary) -> ExitCode {
    match s.failed_steps() {
        0 => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

fn main() -> ExitCode {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_io()
        .enable_time()
        .worker_threads(8)
        .build()
        .unwrap();
    cucumber_tests(rt, false)
}
