use std::time::Duration;

struct History {
    date: String,
    kind: PomodoroType,
    duration: Duration,
}


impl History{
    pub fn loadHistory(){
/// reads from a file like History.json
    }

    pub fn saveHistory(history: History){
        //writes to  a file
    }
}
