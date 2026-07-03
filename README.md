# minish

A small Unix shell, written in Rust, `std` only — no external crates.

It runs a REPL (and a `-c "..."` one-shot mode), tokenizing a command line
with quoting, then executing it: external programs with arguments,
multi-stage pipelines running concurrently, `<`/`>` redirection, and three
in-process builtins (`cd`, `pwd`, `exit`).

```
minish> ls -l | grep ".rs" | wc -l
14
minish> sort < names.txt > sorted.txt
minish> cd /tmp
```

## Why can't `cd` be an external program?

Every process has its own current working directory, tracked by the OS in
that process's own entry in the process table. `chdir()` only ever mutates
the *calling* process's entry — there is no syscall that lets a process
reach out and change a different process's cwd.

If `cd` were a separate binary, the shell would `fork`+`exec` it as a
child. The child could call `chdir()` all it wants, but that only changes
*the child's* cwd. The instant that child exits, its entire process state —
including the directory it changed into — is discarded. The parent shell's
own cwd never moves. You'd type `cd /tmp`, the prompt would print
"success", and then `pwd` would show you right back where you started.

So `cd` has to run *in* the shell process itself, as a function call, not
as a spawned subprocess. The same reasoning is why `exit` and (in fuller
shells) environment-variable assignment are also builtins: anything that
needs to mutate the shell's own process state can't be delegated to a
child that's gone a moment later. `pwd`, by contrast, doesn't strictly need
to be a builtin (it mutates nothing), but it's cheap and traditional to
keep in-process too.

## Build & run

```
cargo build --release
./target/release/minish                   # interactive REPL
./target/release/minish -c "ls | wc -l"   # one-shot, exits with that status
cargo test                                 # lexer + parser unit tests
```

## Layout

- `src/lexer.rs` — `&str -> Vec<Token>`. Pure function, no I/O. Handles
  whitespace splitting, `"..."`/`'...'` grouping (identical behavior, no
  escapes, no `$VAR` expansion), and treats `|`/`<`/`>` as operators except
  inside quotes.
- `src/parser.rs` — `Vec<Token> -> Pipeline`. Pure function, spawns
  nothing. `Pipeline` is a `Vec<Cmd>`; each `Cmd` is `argv` plus optional
  `stdin_from` / `stdout_to` filenames.
- `src/exec.rs` — the **only** module that touches `std::process` or opens
  files for redirection. Tries the three builtins first (for single-stage
  pipelines only — builtin names beat PATH), then falls through to
  spawning real processes.
- `src/main.rs` — the REPL loop and the `-c` one-shot path. Both funnel
  through the same `run_line`, so behavior is identical either way.

## Design notes

**Concurrent pipelines.** All stages are spawned before any of them are
waited on: `Stdio::piped()` connects each stage's stdout to the next
stage's stdin via `child.stdout.take()`, and the whole pipeline is only
`.wait()`-ed on afterward. This is what makes `yes | head -3` terminate —
a sequential "run, wait, then spawn the next" implementation would hang
forever on `yes`, since it never exits on its own.

**No zombies, even on partial failure.** If a redirect target can't be
opened or a command isn't found mid-pipeline, every child that *did*
manage to spawn is still `.wait()`-ed on before `minish` reports the
failure and reprompts. Nothing is ever left running unreaped.

**Redirection.** `> file` opens with `File::create`, which truncates an
existing file or creates a new one. `< file` opens with `File::open` and
fails loudly (printing the OS error) if the file doesn't exist — the
command never runs in that case.

**No panics.** Every fallible step (lexing, parsing, opening files,
spawning, waiting, parsing a status code) returns a `Result`/`Option` and
is handled explicitly. Bad input — an unterminated quote, `ls | | wc`, a
missing command — prints an error and returns to the prompt instead of
crashing the shell.

## Permanently out of scope

Signals, job control, `&&` / `||` / `;`, `$VAR` expansion, globbing.
Ctrl-C killing the shell itself is accepted behavior.

## Stretch goals (not implemented)

`>>` append redirection, `&&`/`||` exit-status chaining, `$VAR`/`$?`
expansion, and hand-rolled `$PATH` resolution (currently `Command::new`
does PATH lookup for us, via `std`).
