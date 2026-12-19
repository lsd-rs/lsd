---
title: lsd
section: 1
header: User Manual
footer: lsd <version>
date: <date>
---

# NAME

lsd - LSDeluxe

# SYNOPSIS

`lsd [FLAGS] [OPTIONS] [--] [FILE]...`

# DESCRIPTION

lsd is a ls command with a lot of pretty colours and some other stuff to enrich and enhance the directory listing experience.

# OPTIONS

`-a`, `--all`
: Do not ignore entries starting with **.**

`-A`, `--almost-all`
: Do not list implied **.** and **..**

`--classic`
: Enable classic mode (POSIX symlink arrows and no colours or icons)

`-L`, `--dereference`
: When showing file information for a symbolic link, show information for the file the link references rather than for the link itself

`-d`, `--directory-only`
: Display directories themselves, and not their contents (recursively when used with --tree)

`-X`, `--extensionsort`
: Sort by file extension

`-g`, `--git`
: Display git status. Directory git status is a reduction of included file statuses (recursively).

`--help`
: Prints help information

`-h`, `--human-readable`
: Display sizes in human-readable units, equivalent to `--size default`. When used with `--size`, the last option wins. `--classic` still selects bytes. With `-s`, applies to allocated space.

`--ignore-config`
: Ignore the configuration file

`--config-file <path>`
: Provide the config file from a custom location

`-F`, `--classify`
: Append indicator (one of \*/=>@|) at the end of the file names. Overrides an earlier `-p`.

`-p`, `--slash`
: Append / indicator to directories. Overrides an earlier `-F`.

`-i`, `--inode`
: Display the index number of each file

`-l`, `--long`
: Display extended file metadata as a table

`-n`, `--numeric-uid-gid`, `--numeric`
: Display a long listing with numeric user and group IDs on Unix

`--no-symlink`
: Do not display symlink target

`--generate-config`
: Generate default configuration file and print to stdout

`-1`, `--oneline`
: Display one entry per line

`-R`, `--recursive`
: Recurse into directories

`-r`, `--reverse`
: Reverse the order of the sort

`--namesort`
: Sort by name

`-s`, `--allocated-size`
: Display the disk space allocated to each file in 1 KiB blocks, rounded up.
  Use `-sh` for human-readable units or `-ls` to see both allocated space and logical file size.
  On Windows, the allocated size is shown as `-`.

`-S`, `--sizesort`
: Sort by size

`-t`, `--timesort`
: Sort by time modified

`--total-size`
: Display the total size of directories

`--tree`
: Recurse into directories and present the result as a tree

`-V`, `--version`
: Prints version information

`-G`, `--gitsort`
: Sort by git status

`-v`, `--versionsort`
: Natural sort of (version) numbers within text

`--blocks <blocks>...`
: Specify the blocks that will be displayed and in what order [possible values: permission, user, group, context, size, allocated_size, date, name, inode, links, git]

`--color <color>...`
: When to use terminal colours [default: auto]  [possible values: always, auto, never]

`--date <date>...`
: How to display date [possible values: date, locale, relative, +date-time-format] [default: date]

`--depth <num>...`
: Stop recursing into directories after reaching specified depth

`--group-dirs <group-dirs>...`
: Sort the directories then the files [default: none]  [possible values: none, first, last]

`--group-directories-first`
: Groups the directories at the top before the files. Same as `--group-dirs=first`

`--hyperlink <hyperlink>...`
: Attach hyperlink to filenames [default: never]  [possible values: always, auto, never]

`--icon <icon>...`
: When to print the icons [default: auto]  [possible values: always, auto, never]

`--icon-theme <icon-theme>...`
: Whether to use fancy or unicode icons [default: fancy]  [possible values: fancy, unicode]

`-I, --ignore-glob <pattern>...`
: Do not display files/directories with names matching the glob pattern(s). More than one can be specified by repeating the argument [default: ]

`--permission <permission>...`
: How to display permissions [default: rwx for linux, attributes for windows]  [possible values: rwx, octal, attributes, disable]

`--size <size>...`
: How to display size [default: default]  [possible values: default, short, bytes]

`--sort <WORD>...`
: Sort by WORD instead of the configured default (name, unless configured otherwise) [possible values: name, size, time, version, extension, git]

`-U`, `--no-sort`
: Do not sort. List entries in directory order

`-Z` `--context`
: Display SELinux or SMACK security context

`--header`
: Display block headers

`-N --literal`
: Print entry names without quoting

`--truncate-owner-after`
: Truncate the user and group names if they exceed a certain number of characters

`--truncate-owner-marker`
: Truncation marker appended to a truncated user or group name

`--system-protected`
: Includes files with the Windows system protection flag set. This is the same as `--all` on other platforms

# ARGS

`<FILE>...`
: A file or directory to list [default: .]

# EXAMPLES

`lsd`
: Display listing for current directory

`lsd /etc`
: Display listing of /etc

`lsd -la`
: Display listing of current directory, including files starting with `.` and the current directory's entry.

# ENVIRONMENT

`LS_COLORS`
: Used to determine color for displaying filenames. See **dir_colors**.

`XDG_CONFIG_HOME`
: A valid absolute path adds `$XDG_CONFIG_HOME/lsd` to the configuration search on Unix. See **FILES**.

`SHELL_COMPLETIONS_DIR` or `OUT_DIR`
: Used to specify the directory for generating a shell completions file. If neither are set, no completions file will be generated. The directory will be created if it does not exist.

# FILES

On Unix, `lsd` searches for each of these optional files independently, in
the following directory order (where available):

1. `$HOME/.config/lsd`.
2. On macOS, `$HOME/Library/Application Support/lsd`.
3. `$XDG_CONFIG_HOME/lsd`, if `XDG_CONFIG_HOME` is a valid absolute path.

The platform configuration directory may coincide with another entry; when
`XDG_CONFIG_HOME` is unset or invalid, the XDG default is `$HOME/.config/lsd`.
Within each directory, `.yaml` is preferred over `.yml`. Directory order takes
precedence over the extension, so a `.yml` file in an earlier directory wins
over a `.yaml` file in a later directory.

`config.yaml` or `config.yml`
: General settings such as the layout, sorting, and columns.

`colors.yaml` or `colors.yml`
: Custom colors, loaded when `color.theme` is set to `custom`.

`icons.yaml` or `icons.yml`
: Icon overrides for the `fancy` icon theme.

For the automatically located general configuration, if the chosen file in a
directory cannot be read or parsed, `lsd` continues to later directories; it
does not try the `.yml` file in that same directory when `.yaml` exists. If no
configuration loads, built-in defaults are used. `--config-file` instead uses
only the specified file and exits on failure; `--ignore-config` skips general
configuration loading.

For each theme, `lsd` selects the first matching file before reading it. If it
cannot be read or parsed, `lsd` uses the built-in theme instead of trying later
files. Theme searches are independent of general configuration file discovery.
