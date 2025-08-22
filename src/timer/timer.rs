use std::{
    sync::{Arc, Mutex},
    thread::{self},
    time::{Duration, Instant},
};

use anyhow::Ok;
use clap::ValueEnum;
use humantime::{format_duration, parse_duration};

///
///This function is incharge of starting a new start_timer.
/// It takes in several args:
///  - minutes
///  - title
///  - history flag which is always true by default
///

#[derive(Debug, Clone, ValueEnum)]
pub enum PomodoroType {
    Work,
    Personal,
    Break,
}

pub(crate) struct Timer {
    duration: Duration,
    elapsed: Duration,
    kind: PomodoroType,
    title: String,
    history: bool,
    paused: bool,
}

impl Timer {
    /// instantiates a new timer
    pub fn new(duration: Duration, kind: PomodoroType, title: String, history: bool) -> Self {
        Timer {
            duration,
            elapsed: Duration::from_secs(0),
            title,
            kind,
            history,
            paused: false,
        }
    }
    pub(crate) fn start(&mut self, paused: Arc<Mutex<bool>>) -> anyhow::Result<()> {
        println!("starting timer...");
        let start = Instant::now();

        for remaining in (1..=self.duration.as_secs()).rev() {
            let d = Duration::from_secs(remaining);
            let human = format_duration(d).to_string();

            print!("\rTime left: {}", human);
            std::io::Write::flush(&mut std::io::stdout()).unwrap();

            // thread::sleep(Duration::from_secs(1));
            //
            //wait  for 1 second, but check pause state repeatedly
            for _ in 0..10 {
                {
                    let is_paused = *paused.lock().unwrap();
                    if is_paused {
                        println!("\nPaused...");
                        //stay paused until unpaused
                        loop {
                            if let std::result::Result::Ok(is_paused) = paused.lock() {
                                if !*is_paused {
                                    println!("Resumed...");
                                    break;
                                }
                                drop(is_paused);
                            }
                            thread::sleep(Duration::from_millis(100));
                        }
                    }
                }

                thread::sleep(Duration::from_millis(100));
            }
        }

        println!("instance: {:?}", start.elapsed());
        Ok(())
    }
    pub fn pause(&mut self) {
        // check elapsed time
        // calculate duration - elapsed to get the new time for play(continue)
    }
    pub fn end(&mut self) {}
}

pub(crate) fn start_timer(
    duration: String,
    kind: PomodoroType,
    title: String,
    history: bool,
    paused: Arc<Mutex<bool>>,
) -> anyhow::Result<()> {
    //create the new timer
    let duration = parse_duration(&duration)?;
    Timer::new(duration, kind, title, history).start(paused)
}

pub(crate) fn pause_timer() -> anyhow::Result<()> {
    // check elapsed time
    // calculate duration - elapsed to get the new time for play(continue)
    log::debug!("starting timer...");
    Ok(())
}
pub(crate) fn end_timer() -> anyhow::Result<()> {
    log::debug!("starting timer...");
    Ok(())
}
