use std::path::Path;

mod makefile;
mod trim_whitespaces;
mod workflow;

fn main() {
    std::env::set_current_dir(dirs::monorepo_root()).unwrap();
    assert!(
        Path::new(".git").is_dir(),
        "Please run the healthcheck from the project root."
    );
    workflow::main();
    trim_whitespaces::main();
    makefile::main();
}
