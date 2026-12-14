//! The Play menu's mini-games: Guess, Catch, Rock-Paper-Club and Whack-a-Rat.
//!
//! Like a training drill, a game is pure logic: `ui.rs` ticks it with real
//! time, `input.rs` sends it the player's choices and `scene.rs` draws it.
//! When it's over, `Pet::play` turns the score into Fun.

use macroquad::rand::gen_range;

/// Guess: rounds of "which way will it go?".
pub const GUESS_ROUNDS: usize = 5;
/// Rock-Paper-Club: rounds won or lost (ties are played again).
pub const DUEL_ROUNDS: usize = 3;
/// Catch: how much food falls.
pub const DROPS: usize = 12;
/// Whack-a-Rat: how many rats pop up, and from how many holes (one for each
/// care button).
pub const RATS: usize = 15;
pub const HOLES: usize = 5;
/// Catch: how far from the pet, in widths of the area it runs about in, a
/// falling food is still caught.
pub const REACH: f32 = 0.18;

/// "Get ready" pause before each round, how long a round's result shows,
/// and how long the player has to choose.
const READY_TIME: f32 = 0.8;
const SHOW_TIME: f32 = 1.1;
const PICK_TIMEOUT: f32 = 6.0;
/// How long a caught food or a whacked rat's word stays up.
const NOTE_TIME: f32 = 0.6;
/// Catch: how fast the pet runs, in widths per second; how long food takes to
/// fall, and the time between drops, from the first drop to the last.
const RUN_SPEED: f32 = 1.1;
const FALL_TIME: (f32, f32) = (2.2, 1.5);
const DROP_GAP: (f32, f32) = (1.3, 0.8);
/// Whack-a-Rat: how long a rat stays up, and the time between rats, from the
/// first rat to the last.
const RAT_UP: (f32, f32) = (1.3, 0.75);
const RAT_GAP: (f32, f32) = (1.0, 0.55);

fn lerp((a, b): (f32, f32), p: f32) -> f32 {
    a + (b - a) * p.clamp(0.0, 1.0)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Guess,
    Catch,
    /// Rock-Paper-Club.
    Duel,
    Whack,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Guess, Kind::Catch, Kind::Duel, Kind::Whack];

    /// Its button on the Play menu: label and icon.
    pub fn button(self) -> (&'static str, &'static str) {
        match self {
            Kind::Guess => ("GUESS", "ico_guess"),
            Kind::Catch => ("CATCH", "ico_catch"),
            Kind::Duel => ("R-P-C", "ico_duel"),
            Kind::Whack => ("WHACK", "ico_whack"),
        }
    }

    /// How many buttons it has in place of the care buttons.
    pub fn choices(self) -> usize {
        match self {
            Kind::Guess | Kind::Catch => 2,
            Kind::Duel => Hand::ALL.len(),
            Kind::Whack => HOLES,
        }
    }

    /// Whether it's played in rounds, with a pip for each, rather than
    /// against the clock.
    pub fn rounds(self) -> Option<usize> {
        match self {
            Kind::Guess => Some(GUESS_ROUNDS),
            Kind::Duel => Some(DUEL_ROUNDS),
            Kind::Catch | Kind::Whack => None,
        }
    }
}

/// A Rock-Paper-Club hand: rock breaks club, club tears scroll, scroll wraps
/// rock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hand {
    Rock,
    Scroll,
    Club,
}

impl Hand {
    pub const ALL: [Hand; 3] = [Hand::Rock, Hand::Scroll, Hand::Club];

    pub fn beats(self, other: Hand) -> bool {
        matches!((self, other), (Hand::Rock, Hand::Club) | (Hand::Club, Hand::Scroll) | (Hand::Scroll, Hand::Rock))
    }

    pub fn name(self) -> &'static str {
        match self {
            Hand::Rock => "ROCK",
            Hand::Scroll => "SCROLL",
            Hand::Club => "CLUB",
        }
    }

    pub fn sprite(self) -> &'static str {
        match self {
            Hand::Rock => "hand_rock",
            Hand::Scroll => "hand_scroll",
            Hand::Club => "hand_club",
        }
    }

    /// What it does to the hand it beats.
    fn verb(self) -> &'static str {
        match self {
            Hand::Rock => "BREAKS",
            Hand::Scroll => "WRAPS",
            Hand::Club => "TEARS",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Win,
    Lose,
    Tie,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    /// A pause before each round, or before the clock starts.
    Ready,
    /// Waiting for the player's choice, or the clock running.
    Play,
    /// Showing how a round went.
    Show(Outcome),
    Done,
}

/// Something that happened in a game, for the UI to play a sound for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cue {
    /// A rat popped up.
    Pop,
    /// A round won, or food caught.
    Hit,
    /// A rat whacked, in this hole.
    Whack(usize),
    Miss,
    Tie,
    Done,
}

/// Catch: a food on its way down.
#[derive(Clone, Copy, Debug)]
pub struct Drop {
    /// Across the pet's area, 0 (left) to 1 (right).
    pub x: f32,
    /// How far it has fallen, 0 (top) to 1 (the pet's reach).
    pub y: f32,
    /// Which food, by index into `Food::ALL`.
    pub food: usize,
    fall: f32,
}

/// A game in progress.
#[derive(Clone, Debug)]
pub struct Game {
    pub kind: Kind,
    pub step: Step,
    /// Seconds into the current step.
    pub t: f32,
    /// Whether each round, food or whack was a hit.
    pub results: Vec<bool>,
    /// The big word over the pet, e.g. "GOT IT!", and how long it shows for
    /// in the games against the clock.
    pub note: &'static str,
    pub note_t: f32,
    /// Guess: whether the player said left, and whether the pet went left.
    pub guess: Option<(bool, bool)>,
    /// Rock-Paper-Club: the player's hand and the pet's.
    pub hands: Option<(Hand, Hand)>,
    /// Catch: where the pet is, 0 to 1, which way it's running (-1, 0 or
    /// 1), and the food falling.
    pub x: f32,
    pub run: f32,
    pub drops: Vec<Drop>,
    /// Catch and Whack-a-Rat: how many foods or rats have come, and the time
    /// to the next.
    pub sent: usize,
    next: f32,
    /// Whack-a-Rat: how long the rat in each hole has left up; 0 for none.
    pub rats: [f32; HOLES],
}

impl Game {
    pub fn new(kind: Kind) -> Game {
        Game {
            kind,
            step: Step::Ready,
            t: 0.0,
            results: Vec::new(),
            note: "",
            note_t: 0.0,
            guess: None,
            hands: None,
            x: 0.5,
            run: 0.0,
            drops: Vec::new(),
            sent: 0,
            next: 0.0,
            rats: [0.0; HOLES],
        }
    }

    pub fn round(&self) -> usize {
        self.results.len()
    }

    pub fn hits(&self) -> usize {
        self.results.iter().filter(|h| **h).count()
    }

    /// Once the game is over: hits out of how many.
    pub fn score(&self) -> Option<(usize, usize)> {
        let of = match self.kind {
            Kind::Guess => GUESS_ROUNDS,
            Kind::Duel => DUEL_ROUNDS,
            Kind::Catch => DROPS,
            // Whacking an empty hole counts against you.
            Kind::Whack => self.results.len().max(RATS),
        };
        (self.step == Step::Done).then(|| (self.hits(), of))
    }

    /// How far through the game it is, 0 to 1, which makes it speed up.
    fn progress(&self, total: usize) -> f32 {
        self.sent as f32 / (total - 1) as f32
    }

    fn show(&mut self, outcome: Outcome, note: &'static str) -> Cue {
        if outcome != Outcome::Tie {
            self.results.push(outcome == Outcome::Win);
        }
        self.step = Step::Show(outcome);
        self.note = note;
        self.t = 0.0;
        match outcome {
            Outcome::Win => Cue::Hit,
            Outcome::Lose => Cue::Miss,
            Outcome::Tie => Cue::Tie,
        }
    }

    /// A food landed or a rat was dealt with, in a game against the clock.
    fn mark(&mut self, hit: bool, note: &'static str) {
        self.results.push(hit);
        self.note = note;
        self.note_t = NOTE_TIME;
    }

    /// Catch: run left (-1), right (1) or stand still (0). Lasts until
    /// changed.
    pub fn steer(&mut self, dir: f32) {
        self.run = dir.clamp(-1.0, 1.0);
    }

    /// Advance by `dt` seconds of real time.
    pub fn update(&mut self, dt: f32) -> Vec<Cue> {
        let mut cues = Vec::new();
        self.t += dt;
        self.note_t = (self.note_t - dt).max(0.0);
        match self.step {
            Step::Ready if self.t >= READY_TIME => {
                self.step = Step::Play;
                self.t = 0.0;
                self.guess = None;
                self.hands = None;
                self.next = 0.0;
            }
            Step::Play => match self.kind {
                Kind::Guess | Kind::Duel if self.t >= PICK_TIMEOUT => cues.push(self.show(Outcome::Lose, "TOO SLOW!")),
                Kind::Catch => self.update_catch(dt, &mut cues),
                Kind::Whack => self.update_whack(dt, &mut cues),
                _ => {}
            },
            Step::Show(_) if self.t >= SHOW_TIME => {
                self.t = 0.0;
                if self.kind.rounds().is_some_and(|n| self.round() >= n) {
                    self.step = Step::Done;
                    cues.push(Cue::Done);
                } else {
                    self.step = Step::Ready;
                }
            }
            _ => {}
        }
        cues
    }

    fn update_catch(&mut self, dt: f32, cues: &mut Vec<Cue>) {
        self.x = (self.x + self.run * RUN_SPEED * dt).clamp(0.0, 1.0);
        self.next -= dt;
        if self.next <= 0.0 && self.sent < DROPS {
            let p = self.progress(DROPS);
            self.drops.push(Drop { x: gen_range(0.05, 0.95), y: 0.0, food: gen_range(0, 4), fall: lerp(FALL_TIME, p) });
            self.sent += 1;
            self.next = lerp(DROP_GAP, p);
        }
        let mut landed = Vec::new();
        for d in self.drops.iter_mut() {
            d.y += dt / d.fall;
            if d.y >= 1.0 {
                landed.push(d.x);
            }
        }
        self.drops.retain(|d| d.y < 1.0);
        for x in landed {
            let hit = (x - self.x).abs() <= REACH;
            self.mark(hit, if hit { "YUM!" } else { "MISSED!" });
            cues.push(if hit { Cue::Hit } else { Cue::Miss });
        }
        if self.sent == DROPS && self.drops.is_empty() {
            self.step = Step::Done;
            cues.push(Cue::Done);
        }
    }

    fn update_whack(&mut self, dt: f32, cues: &mut Vec<Cue>) {
        for h in 0..HOLES {
            if self.rats[h] > 0.0 {
                self.rats[h] -= dt;
                if self.rats[h] <= 0.0 {
                    self.rats[h] = 0.0;
                    self.mark(false, "TOO SLOW!");
                    cues.push(Cue::Miss);
                }
            }
        }
        self.next -= dt;
        let empty: Vec<usize> = (0..HOLES).filter(|h| self.rats[*h] == 0.0).collect();
        if self.next <= 0.0 && self.sent < RATS && !empty.is_empty() {
            let p = self.progress(RATS);
            self.rats[empty[gen_range(0, empty.len())]] = lerp(RAT_UP, p);
            self.sent += 1;
            self.next = lerp(RAT_GAP, p);
            cues.push(Cue::Pop);
        }
        if self.sent == RATS && self.rats.iter().all(|r| *r == 0.0) {
            self.step = Step::Done;
            cues.push(Cue::Done);
        }
    }

    /// The player picked the `i`th button: left or right for Guess, a hand
    /// for Rock-Paper-Club, a hole for Whack-a-Rat. Catch is steered instead.
    pub fn press(&mut self, i: usize) -> Option<Cue> {
        if self.step != Step::Play || i >= self.kind.choices() {
            return None;
        }
        match self.kind {
            Kind::Guess => {
                let said_left = i == 0;
                let went_left = gen_range(0, 2) == 0;
                self.guess = Some((said_left, went_left));
                Some(if said_left == went_left {
                    self.show(Outcome::Win, "GOT IT!")
                } else {
                    self.show(Outcome::Lose, "NOPE!")
                })
            }
            Kind::Duel => {
                let mine = Hand::ALL[i];
                let theirs = Hand::ALL[gen_range(0, Hand::ALL.len())];
                Some(self.duel(mine, theirs))
            }
            Kind::Whack if self.rats[i] > 0.0 => {
                self.rats[i] = 0.0;
                self.mark(true, "BONK!");
                Some(Cue::Whack(i))
            }
            Kind::Whack => {
                self.mark(false, "MISS!");
                Some(Cue::Miss)
            }
            Kind::Catch => None,
        }
    }

    fn duel(&mut self, mine: Hand, theirs: Hand) -> Cue {
        self.hands = Some((mine, theirs));
        if mine == theirs {
            self.show(Outcome::Tie, "TIE!")
        } else if mine.beats(theirs) {
            self.show(Outcome::Win, "YOU WIN!")
        } else {
            self.show(Outcome::Lose, "YOU LOSE!")
        }
    }

    /// The big word over the pet, if one is showing, and whether it's good
    /// news.
    pub fn big(&self) -> Option<(&'static str, bool)> {
        match self.step {
            Step::Show(o) => Some((self.note, o != Outcome::Lose)),
            Step::Play if self.note_t > 0.0 => {
                Some((self.note, self.results.last().copied().unwrap_or(false)))
            }
            _ => None,
        }
    }

    /// What the message bar says.
    pub fn prompt(&self) -> String {
        match (self.step, self.kind) {
            (Step::Ready, Kind::Guess | Kind::Duel) => format!("ROUND {} - GET READY...", self.round() + 1),
            (Step::Ready, _) => "GET READY...".into(),
            (Step::Play, Kind::Guess) => "WHICH WAY WILL IT GO?".into(),
            (Step::Play, Kind::Duel) => "ROCK, SCROLL OR CLUB?".into(),
            (Step::Play, Kind::Catch) => format!("CATCH THE FOOD! {}/{}", self.hits(), DROPS),
            (Step::Play, Kind::Whack) => format!("WHACK THE RATS! {}", self.hits()),
            (Step::Show(_), Kind::Guess) => match self.guess {
                Some((_, true)) => "IT WENT LEFT!".into(),
                Some((_, false)) => "IT WENT RIGHT!".into(),
                None => self.note.into(),
            },
            (Step::Show(o), Kind::Duel) => match (self.hands, o) {
                (Some(_), Outcome::Tie) => "A TIE! GO AGAIN".into(),
                (Some((mine, theirs)), Outcome::Win) => format!("{} {} {}!", mine.name(), mine.verb(), theirs.name()),
                (Some((mine, theirs)), _) => format!("{} {} {}!", theirs.name(), theirs.verb(), mine.name()),
                (None, _) => self.note.into(),
            },
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run until `done` says so (giving up after two minutes), collecting the
    /// cues.
    fn until(g: &mut Game, done: impl Fn(&Game) -> bool) -> Vec<Cue> {
        let mut cues = Vec::new();
        for _ in 0..12000 {
            cues.extend(g.update(0.01));
            if done(g) {
                return cues;
            }
        }
        panic!("game stuck at {:?}", g.step);
    }

    fn to_play(g: &mut Game) {
        until(g, |g| g.step == Step::Play);
    }

    #[test]
    fn rock_scroll_club() {
        for a in Hand::ALL {
            assert!(!a.beats(a));
            let wins = Hand::ALL.iter().filter(|b| a.beats(**b)).count();
            let losses = Hand::ALL.iter().filter(|b| b.beats(a)).count();
            assert_eq!((wins, losses), (1, 1), "{a:?}");
        }
        assert!(Hand::Rock.beats(Hand::Club));
        assert!(Hand::Club.beats(Hand::Scroll));
        assert!(Hand::Scroll.beats(Hand::Rock));
    }

    #[test]
    fn duel_ties_are_replayed() {
        let mut g = Game::new(Kind::Duel);
        to_play(&mut g);
        assert_eq!(g.duel(Hand::Rock, Hand::Rock), Cue::Tie);
        assert_eq!(g.round(), 0);
        assert_eq!(g.prompt(), "A TIE! GO AGAIN");
        to_play(&mut g);
        assert_eq!(g.duel(Hand::Rock, Hand::Club), Cue::Hit);
        assert_eq!(g.prompt(), "ROCK BREAKS CLUB!");
        to_play(&mut g);
        assert_eq!(g.duel(Hand::Rock, Hand::Scroll), Cue::Miss);
        assert_eq!(g.prompt(), "SCROLL WRAPS ROCK!");
        to_play(&mut g);
        assert_eq!(g.press(9), None, "only three hands");
        assert_eq!(g.duel(Hand::Club, Hand::Scroll), Cue::Hit);
        assert_eq!(g.press(2), None, "presses between rounds are ignored");
        let cues = until(&mut g, |g| g.step == Step::Done);
        assert_eq!(cues, vec![Cue::Done]);
        assert_eq!(g.score(), Some((2, DUEL_ROUNDS)));
    }

    #[test]
    fn guess_has_five_rounds_and_a_timeout() {
        let mut g = Game::new(Kind::Guess);
        for _ in 0..GUESS_ROUNDS - 1 {
            to_play(&mut g);
            let cue = g.press(0).unwrap();
            let (said, went) = g.guess.unwrap();
            assert!(said);
            assert_eq!(cue == Cue::Hit, went);
        }
        to_play(&mut g);
        let cues = until(&mut g, |g| g.step != Step::Play);
        assert_eq!(cues, vec![Cue::Miss]);
        assert_eq!(g.note, "TOO SLOW!");
        until(&mut g, |g| g.step == Step::Done);
        let (hits, of) = g.score().unwrap();
        assert_eq!(of, GUESS_ROUNDS);
        assert!(hits < GUESS_ROUNDS);
    }

    #[test]
    fn catch_scores_what_lands_near_the_pet() {
        // Standing still catches only what falls nearby.
        let mut g = Game::new(Kind::Catch);
        until(&mut g, |g| g.step == Step::Done);
        let (hits, of) = g.score().unwrap();
        assert_eq!(of, DROPS);
        assert_eq!(g.results.len(), DROPS);
        assert!(hits < DROPS);

        // Running under each food catches everything.
        let mut g = Game::new(Kind::Catch);
        for _ in 0..12000 {
            if let Some(d) = g.drops.iter().min_by(|a, b| b.y.total_cmp(&a.y)) {
                g.steer((d.x - g.x).signum());
            }
            g.update(0.01);
            if g.step == Step::Done {
                break;
            }
        }
        assert_eq!(g.score(), Some((DROPS, DROPS)));
    }

    #[test]
    fn whacking_rats_and_empty_holes() {
        let mut g = Game::new(Kind::Whack);
        to_play(&mut g);
        let cues = until(&mut g, |g| g.rats.iter().any(|r| *r > 0.0));
        assert_eq!(cues, vec![Cue::Pop]);
        let up = g.rats.iter().position(|r| *r > 0.0).unwrap();
        let empty = (up + 1) % HOLES;
        assert_eq!(g.press(empty), Some(Cue::Miss));
        assert_eq!(g.press(up), Some(Cue::Whack(up)));
        assert_eq!(g.rats[up], 0.0);

        // The rest get away.
        until(&mut g, |g| g.step == Step::Done);
        assert_eq!(g.hits(), 1);
        assert_eq!(g.score(), Some((1, RATS + 1)));
    }
}
