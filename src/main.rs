use std::{
    io::{self, Read},
    sync::{Arc, Mutex},
    thread,
};

use anyhow::bail;
use clap::{Parser, Subcommand};

use crate::timer::timer::PomodoroType;

mod history;
mod timer;

#[derive(Parser, Debug)]
#[command(version="1.0", about="accountability from a terminal perspective", author="Martindevelopske",long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    //start in a separate terminal
    Start {
        #[arg(short, long, default_value = "45m")]
        duration: String,

        #[arg(short, long, default_value = "personal")]
        kind: PomodoroType,

        #[arg(short, long, default_value = "pomodoro")]
        title: String,

        #[arg(long)]
        history: bool,
    },
    //start in the same terminal
    Run {
        #[arg(short, long, default_value = "45m")]
        duration: String,

        #[arg(short, long, default_value = "personal")]
        kind: PomodoroType,

        #[arg(short, long, default_value = "pomodoro")]
        title: String,

        #[arg(long)]
        history: bool,
    },
    Pause,
    End,
}
fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    env_logger::init();

    let args = Args::parse();

    let paused = Arc::new(Mutex::new(false));

    //clone the arc so that both threads can own it.
    let paused_clone = Arc::clone(&paused);

    //thread to listen to key presses like q and r
    thread::spawn(move || {
        let mut buffer = [0; 1];
        let stdin = io::stdin();

        loop {
            // read one byte
            if let Ok(read_exact) = stdin.lock().read_exact(&mut buffer) {
                if buffer[0] == b'p' {
                    let mut p = paused_clone.lock().unwrap();
                    *p = !*p;
                }
            }
        }
    });
    match args.command {
        Command::Start {
            duration,
            kind,
            title,
            history,
        } => {
            println!("starting separate terminal...");
            std::process::Command::new("x-terminal-emulator")
                .arg("-e")
                .arg("bash")
                .arg("-c")
                .arg("cargo run -- run; exec bash") // or "./target/debug/gs run"
                .spawn()
                .expect("Failed to spawn terminal");
            println!("done...");
            Ok(())
        }
        Command::Run {
            duration,
            kind,
            title,
            history,
        } => timer::timer::start_timer(duration, kind, title, history, paused),
        Command::Pause => timer::timer::pause_timer(),
        Command::End => timer::timer::end_timer(),
    }
}
