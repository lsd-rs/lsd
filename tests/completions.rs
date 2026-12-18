use clap::CommandFactory;
use clap_complete::{
    generate,
    shells::{Bash, Fish},
};

include!("../src/app.rs");
include!("../src/completion.rs");

#[test]
fn numeric_options_follow_target_family() {
    for target_unix in [true, false] {
        let mut bash = Vec::new();
        generate(Bash, &mut completion_command(target_unix), "lsd", &mut bash);
        let bash = String::from_utf8(bash).unwrap();
        let mut fish = Vec::new();
        generate(Fish, &mut completion_command(target_unix), "lsd", &mut fish);
        let fish = String::from_utf8(fish).unwrap();

        for option in ["-n", "--numeric-uid-gid", "--numeric"] {
            assert_eq!(
                bash.split_whitespace().any(|word| word == option),
                target_unix,
                "Bash: {option}"
            );
        }
        assert_eq!(
            fish.lines().any(|line| line.contains(" -s n ")),
            target_unix
        );
        for option in ["numeric-uid-gid", "numeric"] {
            assert_eq!(
                fish.lines()
                    .any(|line| line.contains(&format!(" -l {option} "))),
                target_unix,
                "Fish: {option}"
            );
        }
    }
}
