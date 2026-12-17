// Build scripts run on the host, but their completions describe the target.
fn completion_command(target_unix: bool) -> clap::Command {
    let app = Cli::command();

    #[cfg(unix)]
    let app = if target_unix {
        app
    } else {
        clap::Command::new("lsd")
            .disable_help_flag(true)
            .version(env!("CARGO_PKG_VERSION"))
            .args(app.get_arguments().filter(|arg| arg.get_id() != "numeric_uid_gid").cloned())
    };

    // On a non-Unix host the derive omits this Unix-only argument entirely.
    #[cfg(not(unix))]
    let app = if target_unix {
        app.arg(
            clap::Arg::new("numeric_uid_gid")
                .short('n')
                .long("numeric-uid-gid")
                .visible_alias("numeric")
                .action(clap::ArgAction::SetTrue)
                .help("Display extended file metadata with numeric user and group IDs"),
        )
    } else {
        app
    };

    app
}
