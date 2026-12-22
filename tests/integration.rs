extern crate assert_cmd;
extern crate predicates;

use assert_cmd::prelude::*;
use assert_fs::prelude::*;
use predicates::prelude::*;
use std::process::Command;

#[cfg(unix)]
use std::os::unix::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[test]
fn test_runs_okay() {
    cmd().assert().success();
}

#[cfg(unix)]
#[test]
fn test_numeric_owner_and_group_in_long_listing() {
    use std::os::unix::fs::MetadataExt;

    let dir = tempdir();
    let file = dir.child("example");
    file.touch().unwrap();
    let metadata = file.path().metadata().unwrap();
    let uid = metadata.uid().to_string();
    let gid = metadata.gid().to_string();

    for flag in ["-n", "--numeric", "--numeric-uid-gid"] {
        let result = cmd()
            .args(["--ignore-config", flag])
            .arg(dir.path())
            .assert()
            .success();
        let output = std::str::from_utf8(&result.get_output().stdout).unwrap();
        let fields: Vec<_> = output.split_whitespace().collect();
        assert_eq!(&fields[1..3], [uid.as_str(), gid.as_str()]);
        assert_eq!(fields.last(), Some(&"example"));
    }
}

#[test]
fn test_list_empty_directory() {
    cmd()
        .arg("--ignore-config")
        .arg(tempdir().path())
        .assert()
        .stdout(predicate::eq(""));
}

#[test]
fn test_list_almost_all_empty_directory() {
    let matched = "";
    cmd()
        .arg("--almost-all")
        .arg("--ignore-config")
        .arg(tempdir().path())
        .assert()
        .stdout(predicate::eq(matched));

    cmd()
        .arg("-A")
        .arg("--ignore-config")
        .arg(tempdir().path())
        .assert()
        .stdout(predicate::eq(matched));
}

#[test]
fn test_list_all_empty_directory() {
    let matched = "\\.\n\\.\\.\n$";
    cmd()
        .arg("--all")
        .arg("--ignore-config")
        .arg(tempdir().path())
        .assert()
        .stdout(predicate::str::is_match(matched).unwrap());

    cmd()
        .arg("-a")
        .arg("--ignore-config")
        .arg(tempdir().path())
        .assert()
        .stdout(predicate::str::is_match(matched).unwrap());
}

#[test]
fn test_list_populated_directory() {
    let dir = tempdir();
    dir.child("one").touch().unwrap();
    dir.child("two").touch().unwrap();
    cmd()
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match("one\ntwo\n$").unwrap());
}

#[test]
fn test_list_directory_with_slash_indicator() {
    let dir = tempdir();
    dir.child("adir").create_dir_all().unwrap();
    dir.child("bfile").touch().unwrap();
    cmd()
        .arg("--ignore-config")
        .arg("-p")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match("adir/\nbfile\n$").unwrap());
}

#[cfg(unix)]
#[test]
fn test_indicator_precedence_and_directory_symlink() {
    let dir = tempdir();
    dir.child("adir").create_dir_all().unwrap();
    dir.child("bexec").touch().unwrap();
    std::fs::set_permissions(dir.child("bexec"), std::fs::Permissions::from_mode(0o755)).unwrap();
    fs::symlink("adir", dir.child("clink")).unwrap();

    for (args, classify) in [
        (vec!["-F"], true),
        (vec!["-p"], false),
        (vec!["-Fp"], false),
        (vec!["-pF"], true),
        (vec!["-F", "-p"], false),
        (vec!["-p", "-F"], true),
    ] {
        for dereference in [false, true] {
            let expected = match (classify, dereference) {
                (true, false) => "adir/\nbexec*\nclink@\n",
                (true, true) => "adir/\nbexec*\nclink/\n",
                (false, false) => "adir/\nbexec\nclink\n",
                (false, true) => "adir/\nbexec\nclink/\n",
            };
            let mut command = cmd();
            command.args([
                "--ignore-config",
                "--color",
                "never",
                "--icon",
                "never",
                "--no-symlink",
                "-1",
            ]);
            command.args(&args);
            if dereference {
                command.arg("-L");
            }
            command.arg(dir.path()).assert().success().stdout(expected);
        }
    }
}

#[test]
fn test_list_almost_all_populated_directory() {
    let dir = tempdir();
    dir.child("one").touch().unwrap();
    dir.child("two").touch().unwrap();
    cmd()
        .arg("--almost-all")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match("one\ntwo\n$").unwrap());
}

#[test]
fn test_list_all_populated_directory() {
    let dir = tempdir();
    dir.child("one").touch().unwrap();
    dir.child("two").touch().unwrap();
    cmd()
        .arg("--all")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match("\\.\n\\.\\.\none\ntwo\n$").unwrap());
}

#[test]
fn test_almost_sort_with_folder() {
    let tmp = tempdir();
    tmp.child("z").create_dir_all().unwrap();
    tmp.child("z/a").touch().unwrap();

    cmd()
        .current_dir(tmp.path())
        .arg("-a")
        .arg("--ignore-config")
        .arg("z")
        .assert()
        .stdout(predicate::str::is_match("\\.\n\\.\\.\na\n$").unwrap());
}

#[test]
fn test_list_inode_populated_directory() {
    let dir = tempdir();
    dir.child("one").touch().unwrap();
    dir.child("two").touch().unwrap();

    #[cfg(windows)]
    let matched = "- one\n\\- two\n$";
    #[cfg(unix)]
    let matched = "\\d+ +one\n\\d+ +two\n$";

    cmd()
        .arg("--inode")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match(matched).unwrap());
    cmd()
        .arg("-i")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match(matched).unwrap());
}

#[test]
fn test_list_block_inode_populated_directory_without_long() {
    let dir = tempdir();
    dir.child("one").touch().unwrap();
    dir.child("two").touch().unwrap();

    #[cfg(windows)]
    let matched = "- one\n\\- two\n$";
    #[cfg(unix)]
    let matched = "\\d+ +one\n\\d+ +two\n$";

    cmd()
        .arg("--blocks")
        .arg("inode,name")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match(matched).unwrap());
}

#[test]
fn test_list_block_inode_populated_directory_with_long() {
    let dir = tempdir();
    dir.child("one").touch().unwrap();
    dir.child("two").touch().unwrap();

    #[cfg(windows)]
    let matched = "- one\n\\- two\n$";
    #[cfg(unix)]
    let matched = "\\d+ +one\n\\d+ +two\n$";

    cmd()
        .arg("--long")
        .arg("--blocks")
        .arg("inode,name")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match(matched).unwrap());
}

#[test]
fn test_list_inode_with_long_ok() {
    let dir = tempdir();
    cmd()
        .arg("-i")
        .arg("-l")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .success();
}

#[cfg(unix)]
#[test]
fn test_allocated_size() {
    use std::os::unix::fs::MetadataExt;

    let dir = tempdir();
    let data = dir.child("data");
    data.write_binary(&[1; 16384]).unwrap();
    let sparse = dir.child("sparse");
    std::fs::File::create(sparse.path())
        .unwrap()
        .set_len(1024 * 1024)
        .unwrap();

    let data_blocks = data.path().metadata().unwrap().blocks().div_ceil(2);
    let sparse_blocks = sparse.path().metadata().unwrap().blocks().div_ceil(2);
    let width = data_blocks.max(sparse_blocks).to_string().len();
    cmd()
        .args(["--ignore-config", "-s"])
        .arg(dir.path())
        .assert()
        .success()
        .stdout(format!(
            "{data_blocks:>width$} data\n{sparse_blocks:>width$} sparse\n"
        ));

    cmd()
        .current_dir(dir.path())
        .args([
            "--ignore-config",
            "--allocated-size",
            "--blocks",
            "name,allocated_size,size",
            "sparse",
        ])
        .assert()
        .success()
        .stdout(format!("sparse {sparse_blocks} 1.0 MB\n"));
}

#[cfg(windows)]
#[test]
fn test_allocated_size_unavailable() {
    let dir = tempdir();
    dir.child("file").touch().unwrap();

    cmd()
        .args(["--ignore-config", "-s"])
        .arg(dir.path())
        .assert()
        .success()
        .stdout("- file\n");
}

#[cfg(unix)]
#[test]
fn test_list_broken_link_ok() {
    let dir = tempdir();
    let broken_link = dir.path().join("broken-softlink");
    let matched = "No such file or directory";
    fs::symlink("not-existed-file", &broken_link).unwrap();

    cmd()
        .arg(&broken_link)
        .arg("--ignore-config")
        .assert()
        .stderr(predicate::str::contains(matched).not());

    cmd()
        .arg("-l")
        .arg("--ignore-config")
        .arg(broken_link)
        .assert()
        .stderr(predicate::str::contains(matched).not());
}

// ls link
// should show dir content
#[cfg(unix)]
#[test]
fn test_nosymlink_on_non_long() {
    let dir = tempdir();
    dir.child("target").child("inside").touch().unwrap();
    let link = dir.path().join("link");
    let link_icon = "⇒";
    fs::symlink("target", &link).unwrap();

    cmd()
        .arg("--ignore-config")
        .arg(&link)
        .assert()
        .stdout(predicate::str::contains(link_icon).not());
}

// ls -l link
// should show the link itself
#[cfg(unix)]
#[test]
fn test_symlink_on_long() {
    let dir = tempdir();
    dir.child("target").child("inside").touch().unwrap();
    let link = dir.path().join("link");
    let link_icon = "⇒";
    fs::symlink("target", &link).unwrap();

    cmd()
        .arg("-l")
        .arg("--ignore-config")
        .arg(&link)
        .assert()
        .stdout(predicate::str::contains(link_icon));
}

#[cfg(unix)]
#[test]
fn test_dereference_link_right_type_and_no_link() {
    let dir = tempdir();
    dir.child("target").touch().unwrap();
    let link = dir.path().join("link");
    let file_type = ".rw";
    let link_icon = "⇒";
    fs::symlink("target", &link).unwrap();

    cmd()
        .arg("-l")
        .arg("--dereference")
        .arg("--ignore-config")
        .arg(&link)
        .assert()
        .stdout(predicate::str::starts_with(file_type))
        .stdout(predicate::str::contains(link_icon).not());

    cmd()
        .arg("-l")
        .arg("-L")
        .arg("--ignore-config")
        .arg(link)
        .assert()
        .stdout(predicate::str::starts_with(file_type))
        .stdout(predicate::str::contains(link_icon).not());
}

#[cfg(unix)]
#[test]
fn test_dereference_link_broken_link() {
    let dir = tempdir();
    let link = dir.path().join("link");
    fs::symlink("target", &link).unwrap();

    cmd()
        .arg("-l")
        .arg("--dereference")
        .arg("--ignore-config")
        .arg(&link)
        .assert()
        .stderr(predicate::str::contains("No such file or directory"));

    cmd()
        .arg("-l")
        .arg("-L")
        .arg("--ignore-config")
        .arg(link)
        .assert()
        .stderr(predicate::str::contains("No such file or directory"));
}

#[test]
fn test_dereference_link_broken_link_output() {
    let dir = tempdir();

    let link = dir.path().join("link");
    let target = dir.path().join("target");

    #[cfg(unix)]
    fs::symlink(target, &link).unwrap();

    // this needs to be tested on Windows
    // likely to fail because of permission issue
    // see https://doc.rust-lang.org/std/os/windows/fs/fn.symlink_file.html
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(target, &link).expect("failed to create broken symlink");

    cmd()
        .arg("-l")
        .arg("--dereference")
        .arg("--ignore-config")
        .arg(&link)
        .assert()
        .stdout(predicate::str::starts_with("l????????? ? ? ? ?"));

    cmd()
        .arg("-ls")
        .arg("-L")
        .arg("--ignore-config")
        .arg(link)
        .assert()
        .stdout(predicate::str::starts_with("? l????????? ? ? ? ?"));
}

/// should work both tty available and not
#[cfg(unix)]
#[test]
fn test_show_folder_content_of_symlink() {
    let dir = tempdir();
    dir.child("target").child("inside").touch().unwrap();
    let link = dir.path().join("link");
    fs::symlink("target", &link).unwrap();

    cmd()
        .arg("--ignore-config")
        .arg(link)
        .assert()
        .stdout(predicate::str::starts_with("link").not())
        .stdout(predicate::str::starts_with("inside"));
}

/// ls -l link
/// should show the link itself
#[cfg(unix)]
#[test]
fn test_no_show_folder_content_of_symlink_for_long() {
    let dir = tempdir();
    dir.child("target").child("inside").touch().unwrap();
    let link = dir.path().join("link");
    fs::symlink("target", &link).unwrap();

    cmd()
        .arg("-l")
        .arg("--ignore-config")
        .arg(link)
        .assert()
        .stdout(predicate::str::starts_with("lrw"))
        .stdout(predicate::str::contains("⇒"));
}

/// ls -l link/
/// should show the dir content
#[cfg(unix)]
#[test]
fn test_show_folder_content_of_symlink_for_long_tail_slash() {
    let dir = tempdir();
    dir.child("target").child("inside").touch().unwrap();
    let link = dir.path().join("link");
    fs::symlink("target", link).unwrap();

    cmd()
        .arg("-l")
        .arg("--ignore-config")
        .arg(dir.path().join("link/"))
        .assert()
        .stdout(predicate::str::starts_with(".rw"))
        .stdout(predicate::str::contains("⇒").not());
}

#[cfg(unix)]
#[test]
fn test_show_folder_of_symlink_for_long_multi() {
    let dir = tempdir();
    dir.child("target").child("inside").touch().unwrap();
    let link = dir.path().join("link");
    fs::symlink("target", link).unwrap();

    cmd()
        .arg("-l")
        .arg("--ignore-config")
        .arg(dir.path().join("link/"))
        .arg(dir.path().join("link"))
        .assert()
        .stdout(predicate::str::starts_with("lrw"))
        .stdout(predicate::str::contains("link:").not()) // do not show dir content when no /
        .stdout(predicate::str::contains("link/:"));
}

#[test]
fn test_version_sort() {
    let dir = tempdir();
    dir.child("0.3.7").touch().unwrap();
    dir.child("0.11.5").touch().unwrap();
    dir.child("11a").touch().unwrap();
    dir.child("0.2").touch().unwrap();
    dir.child("0.11").touch().unwrap();
    dir.child("1").touch().unwrap();
    dir.child("11").touch().unwrap();
    dir.child("2").touch().unwrap();
    dir.child("22").touch().unwrap();
    cmd()
        .arg("-v")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(
            predicate::str::is_match("0.2\n0.3.7\n0.11\n0.11.5\n1\n2\n11\n11a\n22\n$").unwrap(),
        );
}

#[test]
fn test_version_sort_overwrite_by_timesort() {
    let dir = tempdir();
    dir.child("2").touch().unwrap();
    dir.child("11").touch().unwrap();
    cmd()
        .arg("-v")
        .arg("-t")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match("11\n2\n$").unwrap());
}

#[test]
fn test_version_sort_overwrite_by_sizesort() {
    use std::fs::File;
    use std::io::Write;
    let dir = tempdir();
    dir.child("2").touch().unwrap();
    let larger = dir.path().join("11");
    let mut larger_file = File::create(larger).unwrap();
    writeln!(larger_file, "this is larger").unwrap();
    cmd()
        .arg("-v")
        .arg("-S")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match("11\n2\n$").unwrap());
}

#[cfg(target_os = "linux")]
fn bad_utf8(tmp: &std::path::Path, pre: &str, suf: &str) -> String {
    let mut fname = format!("{}/{}", tmp.display(), pre).into_bytes();
    fname.reserve(2 + suf.len());
    fname.push(0xa7);
    fname.push(0xfd);
    fname.extend(suf.as_bytes());
    unsafe { String::from_utf8_unchecked(fname) }
}

#[test]
#[cfg(target_os = "linux")]
fn test_bad_utf_8_extension() {
    use std::fs::File;
    let tmp = tempdir();
    let fname = bad_utf8(tmp.path(), "bad.extension", "");
    File::create(fname).expect("failed to create file");

    cmd()
        .arg(tmp.path())
        .arg("--ignore-config")
        .assert()
        .stdout(predicate::str::is_match("bad.extension\u{fffd}\u{fffd}\n$").unwrap());
}

#[test]
#[cfg(target_os = "linux")]
fn test_bad_utf_8_name() {
    use std::fs::File;
    let tmp = tempdir();
    let fname = bad_utf8(tmp.path(), "bad-name", ".ext");
    File::create(fname).expect("failed to create file");

    cmd()
        .arg(tmp.path())
        .arg("--ignore-config")
        .assert()
        .stdout(predicate::str::is_match("bad-name\u{fffd}\u{fffd}.ext\n$").unwrap());
}

#[test]
fn test_tree() {
    let tmp = tempdir();
    tmp.child("one").touch().unwrap();
    tmp.child("one.d").create_dir_all().unwrap();
    tmp.child("one.d/two").touch().unwrap();

    cmd()
        .arg(tmp.path())
        .arg("--tree")
        .arg("--ignore-config")
        .assert()
        .stdout(predicate::str::is_match("├── one\n└── one.d\n    └── two\n$").unwrap());
}

#[test]
fn test_tree_header() {
    let tmp = tempdir();
    tmp.child("parent").create_dir_all().unwrap();
    tmp.child("parent/child").touch().unwrap();

    let output = cmd()
        .args([
            "--tree",
            "--header",
            "--blocks",
            "size,name",
            "--color",
            "never",
            "--icon",
            "never",
            "--ignore-config",
        ])
        .arg(tmp.path())
        .output()
        .unwrap();
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(lines.len(), 4, "{stdout}");
    assert!(lines[0].contains("Size"));
    assert!(lines[0].contains("Name"));
    assert!(lines[2].contains("└── parent"));
    assert!(lines[3].contains("└── child"));
    let parent_branch = lines[2].chars().position(|c| c == '└').unwrap();
    let child_branch = lines[3].chars().position(|c| c == '└').unwrap();
    assert_eq!(child_branch, parent_branch + 4);
}

#[test]
fn test_tree_all_not_show_self() {
    let tmp = tempdir();
    tmp.child("one").touch().unwrap();
    tmp.child("one.d").create_dir_all().unwrap();
    tmp.child("one.d/two").touch().unwrap();
    tmp.child("one.d/.hidden").touch().unwrap();

    cmd()
        .arg(tmp.path())
        .arg("--tree")
        .arg("--all")
        .arg("--ignore-config")
        .assert()
        .stdout(
            predicate::str::is_match("├── one\n└── one.d\n    ├── .hidden\n    └── two\n$")
                .unwrap(),
        );
}

#[test]
fn test_tree_show_edge_before_name() {
    let tmp = tempdir();
    tmp.child("one.d").create_dir_all().unwrap();
    tmp.child("one.d/two").touch().unwrap();

    cmd()
        .arg(tmp.path())
        .arg("--tree")
        .arg("--long")
        .arg("--ignore-config")
        .assert()
        .stdout(predicate::str::is_match("└── two\n$").unwrap());
}

#[test]
fn test_tree_d() {
    let tmp = tempdir();
    tmp.child("one").touch().unwrap();
    tmp.child("two").touch().unwrap();
    tmp.child("one.d").create_dir_all().unwrap();
    tmp.child("one.d/one").touch().unwrap();
    tmp.child("one.d/one.d").create_dir_all().unwrap();
    tmp.child("two.d").create_dir_all().unwrap();

    cmd()
        .arg(tmp.path())
        .arg("--tree")
        .arg("-d")
        .arg("--ignore-config")
        .assert()
        .stdout(predicate::str::is_match("├── one.d\n│   └── one.d\n└── two.d\n$").unwrap());
}

#[cfg(unix)]
#[test]
fn test_tree_no_dereference() {
    let tmp = tempdir();
    tmp.child("one.d").create_dir_all().unwrap();
    tmp.child("one.d/samplefile").touch().unwrap();
    let link = tmp.path().join("link");
    fs::symlink("one.d", link).unwrap();

    cmd()
        .arg("--tree")
        .arg("--ignore-config")
        .arg(tmp.path())
        .assert()
        .stdout(
            predicate::str::is_match("├── link ⇒ one.d\n└── one.d\n    └── samplefile\n$").unwrap(),
        );
}

#[cfg(unix)]
#[test]
fn test_tree_dereference() {
    let tmp = tempdir();
    tmp.child("one.d").create_dir_all().unwrap();
    tmp.child("one.d/samplefile").touch().unwrap();
    let link = tmp.path().join("link");
    fs::symlink("one.d", link).unwrap();

    cmd()
        .arg("--ignore-config")
        .arg(tmp.path())
        .arg("--tree")
        .arg("-L")
        .assert()
        .stdout(
            predicate::str::is_match(
                "├── link\n│   └── samplefile\n└── one.d\n    └── samplefile\n$",
            )
            .unwrap(),
        );
}

/// Runs a long listing with the Git column requested and returns its standard output.
#[cfg(not(feature = "no-git"))]
fn git_listing(extra_args: &[&str], paths: &[&std::path::Path]) -> String {
    let output = cmd()
        .args([
            "--long",
            "--git",
            "--header",
            "--color",
            "never",
            "--icon",
            "never",
            "--ignore-config",
        ])
        .args(extra_args)
        .args(paths)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[cfg(not(feature = "no-git"))]
fn has_git_column(stdout: &str) -> bool {
    // The header is underlined even with `--color never`.
    let stdout = stdout.replace("\x1b[4m", "").replace("\x1b[0m", "");
    stdout.split_whitespace().any(|word| word == "Git")
}

#[cfg(not(feature = "no-git"))]
#[test]
fn test_git_column_hidden_outside_repository() {
    let plain = tempdir();
    plain.child("file").touch().unwrap();

    let stdout = git_listing(&[], &[plain.path()]);
    assert!(!has_git_column(&stdout), "{stdout}");
    assert!(stdout.contains("file"), "{stdout}");

    let stdout = git_listing(&["--tree"], &[plain.path()]);
    assert!(!has_git_column(&stdout), "{stdout}");
}

#[cfg(not(feature = "no-git"))]
#[test]
fn test_git_column_shown_inside_repository() {
    let repo = tempdir();
    git2::Repository::init(repo.path()).unwrap();
    repo.child("sub").create_dir_all().unwrap();
    repo.child("sub/file").touch().unwrap();

    // Also in a clean repository, and in a subdirectory of it.
    let stdout = git_listing(&[], &[repo.path()]);
    assert!(has_git_column(&stdout), "{stdout}");
    let stdout = git_listing(&[], &[repo.child("sub").path()]);
    assert!(has_git_column(&stdout), "{stdout}");
    let stdout = git_listing(&["--tree"], &[repo.path()]);
    assert!(has_git_column(&stdout), "{stdout}");
}

#[cfg(not(feature = "no-git"))]
#[test]
fn test_git_column_shown_when_any_path_is_in_repository() {
    let plain = tempdir();
    plain.child("file").touch().unwrap();
    let repo = tempdir();
    git2::Repository::init(repo.path()).unwrap();
    repo.child("file").touch().unwrap();

    for paths in [[plain.path(), repo.path()], [repo.path(), plain.path()]] {
        let stdout = git_listing(&[], &paths);
        // The column is present for every listed path.
        assert_eq!(
            stdout.lines().filter(|l| has_git_column(l)).count(),
            2,
            "{stdout}"
        );
    }
}

#[cfg(not(feature = "no-git"))]
#[test]
fn test_git_column_respects_explicit_blocks() {
    let plain = tempdir();
    plain.child("file").touch().unwrap();

    // Hidden outside of a repository, other blocks are kept.
    let stdout = git_listing(&["--blocks", "permission,git,name"], &[plain.path()]);
    assert!(!has_git_column(&stdout), "{stdout}");
    assert!(
        stdout.contains("Permissions") && stdout.contains("Name"),
        "{stdout}"
    );

    // Only Git blocks: nothing else would be left, so it must not be removed (nor panic).
    cmd()
        .args(["--blocks", "git,git", "--ignore-config"])
        .arg(plain.path())
        .assert()
        .success();

    // As the only block it stays, as there would be nothing left to print.
    cmd()
        .args(["--blocks", "git", "--ignore-config"])
        .arg(plain.path())
        .assert()
        .success()
        .stdout(predicate::str::is_empty().not());
}

#[cfg(all(unix, not(feature = "no-git")))]
#[test]
fn test_git_block_outside_repository_keeps_symlink_to_directory_listed_as_link() {
    let tmp = tempdir();
    tmp.child("target").create_dir_all().unwrap();
    tmp.child("target/inner").touch().unwrap();
    fs::symlink(tmp.child("target").path(), tmp.child("link").path()).unwrap();

    let run = |blocks: &str| {
        let output = cmd()
            .args(["--ignore-config", "--color", "never", "--blocks", blocks])
            .arg(tmp.child("link").path())
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    };
    // `name` alone follows the link (lists the target), while with more columns the link
    // itself is listed. Hiding the Git column must not turn the second case into the first.
    assert!(run("name").contains("inner"));
    assert!(!run("git,name").contains("inner"));
    assert!(!run("permission,git,name").contains("inner"));
}

fn cmd() -> Command {
    Command::new(assert_cmd::cargo_bin!())
}

fn tempdir() -> assert_fs::TempDir {
    assert_fs::TempDir::new().unwrap()
}

#[cfg(unix)]
#[test]
fn test_lower_case_name_icon_match() {
    let dir = tempdir();
    dir.child(".trash").touch().unwrap();
    let test_file = dir.path().join(".trash");

    cmd()
        .arg("--icon")
        .arg("always")
        .arg("--ignore-config")
        .arg(test_file)
        .assert()
        .stdout(predicate::str::contains("\u{f1f8}"));
}

#[cfg(unix)]
#[test]
fn test_upper_case_name_icon_match() {
    let dir = tempdir();
    dir.child(".TRASH").touch().unwrap();
    let test_file = dir.path().join(".TRASH");

    cmd()
        .arg("--icon")
        .arg("always")
        .arg("--ignore-config")
        .arg(test_file)
        .assert()
        .stdout(predicate::str::contains("\u{f1f8}"));
}

#[cfg(unix)]
#[test]
fn test_lower_case_ext_icon_match() {
    let dir = tempdir();
    dir.child("test.7z").touch().unwrap();
    let test_file = dir.path().join("test.7z");

    cmd()
        .arg("--icon")
        .arg("always")
        .arg("--ignore-config")
        .arg(test_file)
        .assert()
        .stdout(predicate::str::contains("\u{f410}"));
}

#[cfg(unix)]
#[test]
fn test_upper_case_ext_icon_match() {
    let dir = tempdir();
    dir.child("test.7Z").touch().unwrap();
    let test_file = dir.path().join("test.7Z");

    cmd()
        .arg("--icon")
        .arg("always")
        .arg("--ignore-config")
        .arg(test_file)
        .assert()
        .stdout(predicate::str::contains("\u{f410}"));
}

#[cfg(unix)]
#[test]
fn test_truncate_owner() {
    let dir = tempdir();
    dir.child("foo").touch().unwrap();

    cmd()
        .arg("-l")
        .arg("--ignore-config")
        .arg("--truncate-owner-after")
        .arg("1")
        .arg("--truncate-owner-marker")
        .arg("…")
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::is_match(" .… .… ").unwrap());
}

#[cfg(unix)]
#[test]
fn test_custom_config_file_parsing() {
    let dir = tempdir();
    dir.child("config.yaml").write_str("layout: tree").unwrap();
    dir.child("folder").create_dir_all().unwrap();
    dir.child("folder/file").touch().unwrap();
    let custom_config = dir.path().join("config.yaml");

    cmd()
        .arg("--config-file")
        .arg(custom_config)
        .arg(dir.child("folder").path())
        .assert()
        .stdout(predicate::str::is_match("folder\n└── file").unwrap());
}

#[test]
fn test_missing_custom_config_file_fails_without_panic() {
    let dir = tempdir();

    cmd()
        .arg("--config-file")
        .arg(dir.path().join("does_not_exist.yaml"))
        .arg(dir.path())
        .assert()
        .failure()
        .stderr(predicate::str::starts_with("lsd: "))
        .stderr(predicate::str::contains("panicked at").not());
}

#[test]
fn test_malformed_custom_config_file_fails_without_panic() {
    let dir = tempdir();
    dir.child("config.yaml")
        .write_str("display: bogus")
        .unwrap();

    cmd()
        .arg("--config-file")
        .arg(dir.path().join("config.yaml"))
        .arg(dir.path())
        .assert()
        .failure()
        .stderr(predicate::str::starts_with("lsd: "))
        .stderr(predicate::str::contains("panicked at").not());
}

#[test]
fn test_cannot_access_file_exit_status() {
    let dir = tempdir();
    let does_not_exist = dir.path().join("does_not_exist");

    let status = cmd()
        .arg("-l")
        .arg("--ignore-config")
        .arg(does_not_exist)
        .status()
        .unwrap()
        .code()
        .unwrap();

    assert_eq!(status, 2)
}

#[cfg(unix)]
#[test]
fn test_cannot_access_subdir_exit_status() {
    let tmp = tempdir();

    let readonly = std::fs::Permissions::from_mode(0o400);
    tmp.child("d/subdir/onemore").create_dir_all().unwrap();

    std::fs::set_permissions(tmp.child("d").path().join("subdir"), readonly).unwrap();

    let status = cmd()
        .arg("--tree")
        .arg("--ignore-config")
        .arg(tmp.child("d").path())
        .status()
        .unwrap()
        .code()
        .unwrap();

    assert_eq!(status, 1)
}

#[test]
fn test_date_custom_format_supports_nanos_with_length() {
    let dir = tempdir();
    dir.child("one").touch().unwrap();
    dir.child("two").touch().unwrap();

    cmd()
        .arg("-l")
        .arg("--date")
        .arg("+testDateFormat%.3f")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(
            // Chrono uses the active locale's decimal separator for `%.3f`.
            // Accept all three supported separators, including `٫` in ps_AF.
            predicate::str::is_match("testDateFormat[.,٫][0-9]{3}")
                .unwrap()
                .count(2),
        );
}

#[test]
fn test_date_custom_format_supports_padding() {
    let dir = tempdir();
    dir.child("one").touch().unwrap();
    dir.child("two").touch().unwrap();

    cmd()
        .arg("-l")
        .arg("--date")
        .arg("+testDateFormat%_d")
        .arg("--ignore-config")
        .arg(dir.path())
        .assert()
        .stdout(
            predicate::str::is_match("testDateFormat[\\s0-9]{2}")
                .unwrap()
                .count(2),
        );
}

/// `date +%X` in the POSIX C locale is 24-hour (`17:18:32`). A custom `--date`
/// format must follow that, not the en_US 12-hour form (`05:18:32 PM`).
#[cfg(unix)]
#[test]
fn test_date_percent_x_c_locale_is_24_hour() {
    assert_percent_x_contains(&["LC_ALL=C"], "2023-10-15 17:18:32");
}

/// `LC_TIME` selects the time locale even when `LANG`/`LC_CTYPE` stay `en_US`.
#[cfg(unix)]
#[test]
fn test_date_percent_x_honors_lc_time() {
    assert_percent_x_contains(
        &[
            "LC_ALL=",
            "LANG=en_US.UTF-8",
            "LC_CTYPE=en_US.UTF-8",
            "LC_TIME=C",
        ],
        "2023-10-15 17:18:32",
    );
}

#[test]
fn test_date_unsafe_locales_fall_back_to_c() {
    let dir = tempdir();
    let file = dir.child("sample");
    file.touch().unwrap();
    for date in ["+%X", "+%x", "locale"] {
        let run = |locale: &str| {
            cmd()
                .env("LC_ALL", locale)
                .args([
                    "-l",
                    "--icon",
                    "never",
                    "--color",
                    "never",
                    "--date",
                    date,
                    "--ignore-config",
                ])
                .arg(file.path())
                .assert()
                .success()
                .get_output()
                .stdout
                .clone()
        };
        let expected = run("C");
        for locale in ["fa_IR.UTF-8", "my_MM.UTF-8", "not_a_locale"] {
            assert_eq!(run(locale), expected, "{locale} {date}");
        }
    }
}

#[cfg(unix)]
#[test]
fn test_non_unicode_lc_all_falls_back_to_c_without_using_lang() {
    use std::os::unix::ffi::OsStringExt;
    assert_percent_x_contains(
        &["LC_ALL=", "LC_TIME=en_US.UTF-8", "LANG=en_US.UTF-8"],
        "2023-10-15 05:18:32 PM",
    );
    let dir = tempdir();
    let file = dir.child("sample");
    file.touch().unwrap();
    assert!(
        std::process::Command::new("touch")
            .args(["-t", "202310151718.32"])
            .arg(file.path())
            .status()
            .unwrap()
            .success()
    );
    cmd()
        .env("LC_ALL", std::ffi::OsString::from_vec(vec![0xff]))
        .env("LC_TIME", "en_US.UTF-8")
        .args([
            "-l",
            "--icon",
            "never",
            "--color",
            "never",
            "--date",
            "+%Y-%m-%d %X",
            "--ignore-config",
        ])
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("2023-10-15 17:18:32"));
}

#[cfg(unix)]
fn assert_percent_x_contains(env: &[&str], expected: &str) {
    let dir = tempdir();
    let file = dir.child("sample");
    file.touch().unwrap();
    let status = std::process::Command::new("touch")
        .args(["-t", "202310151718.32"])
        .arg(file.path())
        .status()
        .expect("touch");
    assert!(status.success(), "touch failed to set mtime");

    let mut command = cmd();
    command.env_remove("LC_ALL");
    command.env_remove("LC_TIME");
    command.env_remove("LC_CTYPE");
    command.env_remove("LANG");
    for assignment in env {
        match assignment.split_once('=') {
            Some((key, "")) => {
                command.env_remove(key);
            }
            Some((key, value)) => {
                command.env(key, value);
            }
            None => panic!("expected KEY=VALUE, got {assignment}"),
        }
    }

    command
        .args([
            "-l",
            "--icon",
            "never",
            "--color",
            "never",
            "--date",
            "+%Y-%m-%d %X",
            "--ignore-config",
        ])
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains(expected));
}

#[test]
fn test_all_directory() {
    let dir = tempdir();
    dir.child("target/subdir-one").touch().unwrap();
    dir.child("target/subdir-two").touch().unwrap();

    cmd()
        .current_dir(dir.path())
        .arg("-a")
        .arg("-d")
        .arg("--ignore-config")
        .arg("--color=never")
        .arg("--icon=never")
        .arg("target")
        .assert()
        .success()
        .stdout("target\n");
}

#[test]
fn test_multiple_files() {
    let dir = tempdir();
    dir.child("one").touch().unwrap();
    dir.child("two").touch().unwrap();

    cmd()
        .current_dir(dir.path())
        .arg("--ignore-config")
        .arg("--color=never")
        .arg("--icon=never")
        .arg("-1")
        .args(["one", "two"])
        .assert()
        .success()
        .stdout("one\ntwo\n");
}

#[cfg(windows)]
#[test]
fn test_windows_symlink_cwd_lists_contents() {
    let dir = tempdir();
    let target = dir.path().join("target");
    dir.child("target/inside").write_str("hello").unwrap();
    dir.child("target/sub/nested").touch().unwrap();

    let child_link = target.join("child_link");
    std::os::windows::fs::symlink_file(target.join("inside"), &child_link)
        .expect("failed to create child file symlink");

    let link = dir.path().join("link");
    std::os::windows::fs::symlink_dir(&target, &link).expect("failed to create directory symlink");

    // `lsd -l` inside a symlinked cwd must list target contents and keep child symlinks as symlinks.
    cmd()
        .current_dir(&link)
        .arg("-l")
        .arg("--ignore-config")
        .assert()
        .success()
        .stdout(predicate::str::contains("inside"))
        .stdout(predicate::str::contains("sub"))
        .stdout(predicate::str::is_match("(?m)^l.*child_link ⇒").unwrap())
        .stdout(predicate::str::is_match("(?m)^l.* \\. ⇒").unwrap().not());

    // `lsd -a` inside a symlinked cwd must show `.` as a directory, not `. ⇒ target`.
    cmd()
        .current_dir(&link)
        .arg("-a")
        .arg("--ignore-config")
        .assert()
        .success()
        .stdout(predicate::str::is_match("(?m)^\\.$").unwrap())
        .stdout(predicate::str::is_match("(?m)^\\.\\.$").unwrap())
        .stdout(predicate::str::contains("inside"))
        .stdout(predicate::str::is_match("(?m)^\\. ⇒").unwrap().not());

    // `lsd -la` inside a symlinked cwd must list `.`, `..`, and contents with `.` as a directory.
    cmd()
        .current_dir(&link)
        .arg("-la")
        .arg("--ignore-config")
        .assert()
        .success()
        .stdout(predicate::str::is_match("(?m)^d.* \\.$").unwrap())
        .stdout(predicate::str::is_match("(?m)^d.* \\.\\.$").unwrap())
        .stdout(predicate::str::contains("inside"))
        .stdout(predicate::str::is_match("(?m)^l.* \\. ⇒").unwrap().not());

    cmd()
        .current_dir(&link)
        .args(["-lA", "--system-protected", "--ignore-config"])
        .assert()
        .success()
        .stdout(predicate::str::contains("inside"))
        .stdout(predicate::str::is_match(r"(?m)^d.* \.\.?$").unwrap().not());

    // `lsd --tree -l` inside a symlinked cwd must traverse and show nested children.
    cmd()
        .current_dir(&link)
        .arg("--tree")
        .arg("-l")
        .arg("--ignore-config")
        .assert()
        .success()
        .stdout(predicate::str::is_match("(?m)^d.* \\.$").unwrap())
        .stdout(predicate::str::contains("inside"))
        .stdout(predicate::str::contains("nested"))
        .stdout(predicate::str::is_match("(?m)^l.* \\. ⇒").unwrap().not());

    // `lsd -ld` inside a symlinked cwd must show `.` as a directory without `⇒`.
    cmd()
        .current_dir(&link)
        .arg("-ld")
        .arg("--ignore-config")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("d"))
        .stdout(predicate::str::contains("⇒").not());

    // `lsd -l ..` and `lsd -la` inside a subdirectory of a symlink must treat `..` as a directory.
    let sub_via_link = link.join("sub");
    cmd()
        .current_dir(&sub_via_link)
        .arg("-l")
        .arg("--ignore-config")
        .arg("..")
        .assert()
        .success()
        .stdout(predicate::str::contains("inside"))
        .stdout(predicate::str::contains("sub"))
        .stdout(predicate::str::is_match("(?m)^l.* \\.\\. ⇒").unwrap().not());

    cmd()
        .current_dir(&sub_via_link)
        .arg("-la")
        .arg("--ignore-config")
        .assert()
        .success()
        .stdout(predicate::str::is_match("(?m)^d.* \\.\\.$").unwrap())
        .stdout(predicate::str::contains("nested"))
        .stdout(predicate::str::contains("⇒").not());

    // From the parent directory, `lsd -l link` (without trailing separator) still shows the link itself,
    // while `lsd -l link\` and `lsd -l link/` dereference and list the target directory contents.
    cmd()
        .current_dir(dir.path())
        .arg("-l")
        .arg("--ignore-config")
        .arg("link")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("l"))
        .stdout(predicate::str::contains("⇒"));

    for with_sep in ["link\\", "link/", "link\\."] {
        cmd()
            .current_dir(dir.path())
            .arg("-l")
            .arg("--ignore-config")
            .arg(with_sep)
            .assert()
            .success()
            .stdout(predicate::str::contains("inside"))
            .stdout(predicate::str::contains("sub"))
            .stdout(predicate::str::is_match("(?m)^l.* child_link ⇒").unwrap())
            .stdout(predicate::str::is_match("(?m)^l.* link").unwrap().not());
    }

    // A broken directory symlink with a trailing separator fails with MajorIssue (matching Unix `lstat`).
    let broken = dir.path().join("broken_dir");
    std::os::windows::fs::symlink_dir(dir.path().join("missing"), &broken)
        .expect("failed to create broken directory symlink");
    let status = cmd()
        .current_dir(dir.path())
        .arg("-l")
        .arg("--ignore-config")
        .arg("broken_dir\\")
        .status()
        .unwrap()
        .code()
        .unwrap();
    assert_eq!(status, 2);
}

#[cfg(windows)]
#[test]
fn test_windows_junction_cwd_lists_contents() {
    let dir = tempdir();
    let target = dir.path().join("target");
    dir.child("target/100b.txt")
        .write_binary(&[b'a'; 100])
        .unwrap();

    let junc = dir.path().join("junc");
    let mklink = Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&junc)
        .arg(&target)
        .output()
        .expect("failed to run mklink /J");
    assert!(
        mklink.status.success(),
        "mklink /J failed: {}",
        String::from_utf8_lossy(&mklink.stderr)
    );

    // `lsd -l` inside a junction cwd lists its contents.
    cmd()
        .current_dir(&junc)
        .arg("-l")
        .arg("--ignore-config")
        .assert()
        .success()
        .stdout(predicate::str::contains("100b.txt"))
        .stdout(predicate::str::contains("⇒").not());

    // `lsd -ld --total-size` inside a junction cwd treats `.` as a directory and totals its contents.
    cmd()
        .current_dir(&junc)
        .arg("-ld")
        .arg("--total-size")
        .arg("--ignore-config")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("d"))
        .stdout(predicate::str::contains("100 B"))
        .stdout(predicate::str::contains("⇒").not());

    // From parent, `lsd -l junc` shows the junction link, whereas `lsd -l junc\` lists contents.
    cmd()
        .current_dir(dir.path())
        .arg("-l")
        .arg("--ignore-config")
        .arg("junc")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("l"))
        .stdout(predicate::str::contains("⇒"));

    cmd()
        .current_dir(dir.path())
        .arg("-l")
        .arg("--ignore-config")
        .arg("junc\\")
        .assert()
        .success()
        .stdout(predicate::str::contains("100b.txt"))
        .stdout(predicate::str::contains("⇒").not());
}

#[cfg(unix)]
#[test]
fn test_allocated_size_directory_symlink_semantics() {
    let dir = tempdir();
    dir.child("target").child("inside").touch().unwrap();
    let link = dir.path().join("link");
    fs::symlink("target", &link).unwrap();

    for args in [&["-s"][..], &["-s", "-L"][..]] {
        cmd()
            .args(["--ignore-config", "--color", "never", "--icon", "never"])
            .args(args)
            .arg(&link)
            .assert()
            .success()
            .stdout(predicate::str::contains("inside"))
            .stdout(predicate::str::contains("⇒").not());
    }
    cmd()
        .args([
            "--ignore-config",
            "-ls",
            "--color",
            "never",
            "--icon",
            "never",
        ])
        .arg(&link)
        .assert()
        .success()
        .stdout(predicate::str::contains("⇒"))
        .stdout(predicate::str::contains("inside").not());
}

#[test]
fn test_allocated_size_tree_layouts() {
    let dir = tempdir();
    let folder = dir.child("folder");
    folder.child("file").touch().unwrap();
    let config = dir.child("config.yaml");
    config.write_str("layout: tree\n").unwrap();
    for args in [
        vec!["--config-file", config.path().to_str().unwrap(), "-s"],
        vec!["--ignore-config", "--tree", "-s"],
    ] {
        cmd()
            .args(args)
            .args(["--color", "never", "--icon", "never"])
            .arg(folder.path())
            .assert()
            .success()
            .stdout(predicate::str::contains("└── file"));
    }
}
