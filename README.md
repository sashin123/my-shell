# my-shell

A Unix shell written in Rust, built to learn how a shell talks to the operating system. It starts as a basic REPL and grows toward the real thing.

## What a shell is

A shell is essentially an infinite loop that passes information between a user and the operating system. It takes input, works out which program to run, asks the OS to start that program, waits for it to finish, then asks for the next command.

Broken into parts:

1. **Prompt and reader (input):** prints a prompt to show it's waiting, then reads a line. Type a command and press Enter.
2. **Parser (understanding):** breaks the raw text into meaningful pieces. In `ls -la`, the command is `ls` and its argument is `-la`.
3. **Executor (action):** decides how to run the command. A few commands run inside the shell itself (built-ins), but most ask the OS to launch an external program.
4. **Process management (waiting):** pauses the shell while the external program runs, so the prompt doesn't interrupt its output.

## Quick start

Requires Rust (edition 2024).

```bash
cargo run
```

```
my-shell> echo hi
hi
my-shell> cd /tmp
my-shell> pwd
/private/tmp
my-shell> exit
```

## What works today

- A `my-shell> ` prompt and a read loop. Blank lines are skipped.
- Splitting input on whitespace into a command and its arguments.
- Built-ins: `exit`, and `cd <dir>` (`cd` with no argument goes to `/`).
- External commands: started with `std::process::Command`, and the shell waits for each one to finish. An unknown command prints an error and the shell keeps running.
- Ctrl+D (end of input) exits cleanly.

## Not yet supported

- Quotes (`echo "a b"` is split into two arguments)
- Pipes (`|`) and redirection (`>`, `<`)
- Environment variables (`$HOME`) and `~`
- Signal handling (Ctrl+C currently stops the shell too, not just the running command)

## Credits

Co-authored with Claude (Anthropic). I wrote the shell code and the notes this README is based on. Claude turned the notes into this README.
