// T2-App: Zustandsmaschine mit Transitionen, Ereignis-Historie und Energie.
// Ein kleiner Auftrags-/Roboterautomat: Idle -> Running <-> Paused -> Done.
#[derive(Clone, Copy, PartialEq)]
enum State {
    Idle,
    Running,
    Paused,
    Done,
}

#[derive(Clone, Copy, PartialEq)]
enum Event {
    Start,
    Pause,
    Resume,
    Tick,
    Finish,
    Reset,
}

struct Machine {
    state: State,
    ticks: i32,
    events: i32,
    invalid: i32,
    energy: i32,
}

fn state_tag(s: State) -> i32 {
    match s {
        State::Idle => 1,
        State::Running => 2,
        State::Paused => 3,
        State::Done => 4,
    }
}

fn event_text(e: Event) -> &'static str {
    match e {
        Event::Start => "S",
        Event::Pause => "P",
        Event::Resume => "R",
        Event::Tick => "t",
        Event::Finish => "F",
        Event::Reset => "Z",
    }
}

fn make_event(k: i32) -> Event {
    if k == 0 {
        Event::Start
    } else if k == 1 {
        Event::Pause
    } else if k == 2 {
        Event::Resume
    } else if k == 3 {
        Event::Tick
    } else if k == 4 {
        Event::Finish
    } else {
        Event::Reset
    }
}

impl Machine {
    fn new() -> Machine {
        Machine {
            state: State::Idle,
            ticks: 0,
            events: 0,
            invalid: 0,
            energy: 20,
        }
    }

    fn step(&mut self, ev: Event) {
        self.events += 1;
        if self.state == State::Idle {
            if ev == Event::Start {
                self.state = State::Running;
                self.ticks = 0;
            } else if ev == Event::Tick {
                if self.energy > 0 {
                    self.energy -= 1;
                }
            } else if ev == Event::Reset {
                self.energy = 20;
                self.ticks = 0;
            } else {
                self.invalid += 1;
            }
        } else if self.state == State::Running {
            if ev == Event::Tick {
                self.ticks += 1;
                if self.energy > 0 {
                    self.energy -= 1;
                } else {
                    self.state = State::Idle;
                    self.invalid += 1;
                }
            } else if ev == Event::Pause {
                self.state = State::Paused;
            } else if ev == Event::Finish {
                self.state = State::Done;
            } else if ev == Event::Reset {
                self.state = State::Idle;
                self.ticks = 0;
                self.energy = 20;
            } else {
                self.invalid += 1;
            }
        } else if self.state == State::Paused {
            if ev == Event::Resume {
                self.state = State::Running;
            } else if ev == Event::Finish {
                self.state = State::Done;
            } else if ev == Event::Reset {
                self.state = State::Idle;
                self.ticks = 0;
                self.energy = 20;
            } else if ev == Event::Tick {
                if self.energy > 0 {
                    self.energy -= 1;
                }
            } else {
                self.invalid += 1;
            }
        } else if ev == Event::Reset {
            self.state = State::Idle;
            self.ticks = 0;
            self.energy = 20;
        } else if ev == Event::Tick {
            if self.energy > 0 {
                self.energy -= 1;
            }
        } else {
            self.invalid += 1;
        }
    }
}

fn build_events(n: i32) -> Vec<Event> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 8 + base % 7;
    let mut events: Vec<Event> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let ev: Event = make_event((i * 7 + base) % 6);
        events.push(ev);
        i += 1;
    }
    events
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let events: Vec<Event> = build_events(n);
    let mut machine: Machine = Machine::new();
    let mut history: String = String::new();
    let mut i: i32 = 0;
    while i < events.len() as i32 {
        let ev: Event = events[i as usize];
        machine.step(ev);
        history.push_str(event_text(ev));
        i += 1;
    }
    let tag: i32 = state_tag(machine.state);
    tag * 100000
        + machine.ticks * 1000
        + machine.events * 100
        + machine.invalid * 10
        + machine.energy
        + history.len() as i32 * 3
        + n
}
