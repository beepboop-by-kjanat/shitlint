# shitlint-cli

The [executable](../../src/main.rs) calls [`Command::from_args`](src/command.rs)
to parse arguments and show help. For `shitlint check`, it passes the engine and
paths to [`check`](src/lib.rs).

```sh
printf 'hello' | shitlint check -
```

The CLI prints `-:1:6: missing-final-newline: Add a final newline.` and exits
with code 1. The dash identifies standard input. Lines and columns start at 1,
and columns count Unicode scalar values.

If a [file read](../files/src/lib.rs) fails, `check` prints the error on standard
error, checks the other paths and returns exit code 2.
