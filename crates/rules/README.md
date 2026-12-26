# shitlint-rules

The [executable](../../src/main.rs) calls [`engine()`](src/lib.rs) to enable
all three checks.

- [Trailing whitespace](src/trailing_whitespace.rs) flags spaces and tabs at the end of a line.
- [Mixed line endings](src/mixed_line_endings.rs) compares each ending with the first. For `"a\r\nb\n"`, it reports `Replace LF with CRLF.` on line 2.
- [Missing final newline](src/missing_final_newline.rs) flags a nonempty document whose last line ends without a line break.

To add a check in your application, call [`builtins()`](src/lib.rs), push your
rule onto the returned vector and pass it to `Engine::new`. The
[custom rule test](../../tests/custom_rule.rs) shows how to flag `FIXME`.
