use crate::parser::{Cmd, Pipeline};
use std::fs::File;
use std::io;
use std::process::{Child, ChildStdout, Command, Stdio};
pub fn run_pipeline(pipeline: &Pipeline) -> i32 {
    if pipeline.commands.len() == 1 {
        if let Some(status) = try_builtin(&pipeline.commands[0]) {
            return status;
        }
    }
    run_external_pipeline(pipeline)
}
fn try_builtin(cmd: &Cmd) -> Option<i32> {
    match cmd.argv[0].as_str() {
        "cd" => Some(builtin_cd(cmd)),
        "pwd" => Some(builtin_pwd(cmd)),
        "exit" => builtin_exit(cmd), 
        _ => None,
    }
}

fn builtin_cd(cmd: &Cmd) -> i32 {
    let target = if cmd.argv.len() > 1 {
        cmd.argv[1].clone()
    } else {
        match std::env::var("HOME") {
            Ok(h) => h,
            Err(_) => {
                eprintln!("minish: cd: HOME not set");
                return 1;
            }
        }
    };

    match std::env::set_current_dir(&target) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("minish: cd: {}: {}", target, e);
            1
        }
    }
}

fn builtin_pwd(cmd: &Cmd) -> i32 {
    match std::env::current_dir() {
        Ok(path) => write_builtin_output(&format!("{}\n", path.display()), &cmd.stdout_to),
        Err(e) => {
            eprintln!("minish: pwd: {}", e);
            1
        }
    }
}

fn builtin_exit(cmd: &Cmd) -> ! {
    let code = cmd
        .argv
        .get(1)
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);
    std::process::exit(code);
}
fn write_builtin_output(text: &str, stdout_to: &Option<String>) -> i32 {
    use std::io::Write;
    match stdout_to {
        None => {
            print!("{}", text);
            0
        }
        Some(path) => match File::create(path).and_then(|mut f| f.write_all(text.as_bytes())) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("minish: {}: {}", path, e);
                1
            }
        },
    }
}
fn run_external_pipeline(pipeline: &Pipeline) -> i32 {
    let n = pipeline.commands.len();
    let mut children: Vec<Child> = Vec::with_capacity(n);
    let mut prev_stdout: Option<ChildStdout> = None;
    let mut failure_status: Option<i32> = None;

    for (i, cmd) in pipeline.commands.iter().enumerate() {
        let mut command = Command::new(&cmd.argv[0]);
        command.args(&cmd.argv[1..]);

        if let Err(e) = configure_stdin(&mut command, cmd, &mut prev_stdout) {
            eprintln!("minish: {}: {}", cmd.stdin_from.as_deref().unwrap_or(""), e);
            failure_status = Some(1);
            break;
        }

        let is_last = i + 1 == n;
        if let Err(e) = configure_stdout(&mut command, cmd, is_last) {
            eprintln!("minish: {}: {}", cmd.stdout_to.as_deref().unwrap_or(""), e);
            failure_status = Some(1);
            break;
        }

        command.stderr(Stdio::inherit());

        match command.spawn() {
            Ok(mut child) => {
                prev_stdout = child.stdout.take();
                children.push(child);
            }
            Err(_) => {
                eprintln!("minish: command not found: {}", cmd.argv[0]);
                failure_status = Some(127);
                break;
            }
        }
    }

    let mut last_status = failure_status.unwrap_or(0);
    for mut child in children {
        match child.wait() {
            Ok(status) => {
                if failure_status.is_none() {
                    last_status = status.code().unwrap_or(1);
                }
            }
            Err(_) => {
                if failure_status.is_none() {
                    last_status = 1;
                }
            }
        }
    }

    last_status
}

fn configure_stdin(
    command: &mut Command,
    cmd: &Cmd,
    prev_stdout: &mut Option<ChildStdout>,
) -> io::Result<()> {
    if let Some(infile) = &cmd.stdin_from {
        let f = File::open(infile)?;
        command.stdin(Stdio::from(f));
    } else if let Some(prev) = prev_stdout.take() {
        command.stdin(Stdio::from(prev));
    } else {
        command.stdin(Stdio::inherit());
    }
    Ok(())
}

fn configure_stdout(command: &mut Command, cmd: &Cmd, is_last: bool) -> io::Result<()> {
    if let Some(outfile) = &cmd.stdout_to {
        let f = File::create(outfile)?;
        command.stdout(Stdio::from(f));
    } else if !is_last {
        command.stdout(Stdio::piped());
    } else {
        command.stdout(Stdio::inherit());
    }
    Ok(())
}
