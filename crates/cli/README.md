# shitlint-cli

Use `Command::from_args()` to parse `shitlint` arguments. For `Command::Check`,
pass your engine and the paths to `shitlint_cli::check`. It prints findings
to stdout, writes input errors to stderr and returns a `Status`.

| Status     | Exit code | Meaning                                |
| ---------- | --------- | -------------------------------------- |
| `Clean`    | 0         | All inputs passed.                     |
| `Findings` | 1         | At least one rule reported a problem.  |
| `Error`    | 2         | Shitlint could not complete the check. |

Directory scans respect `.gitignore` and `.ignore`. If `assets/logo.png`
contains a NUL byte, `shitlint check assets` skips it. When you name the file
explicitly, `shitlint check assets/logo.png` reports the NUL byte and exits
with code 2.

Pass the same engine and paths to `shitlint_cli::fix` to update files in place.
A single `-` sends corrected standard input to stdout. Shitlint reports any
remaining findings on stderr and returns the status of the corrected text.
