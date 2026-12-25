//! Is everything heard that should be? No speaker is needed: the game writes down what it would play.

use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::Rect,
};
use rust_dungeon::{
    endings::{ending, noises},
    game::Game,
    rng::Rng,
    screens::{self, Pile, Screen, Title},
    sound::{Mood, Noise, Tune},
};
use std::time::{Duration, Instant};

struct Ear {
    game: Game,
    pile: Pile,
    buf: Buffer,
}

impl Ear {
    fn new(seed: u64, open: impl FnOnce(&mut Game) -> Box<dyn Screen>) -> Self {
        let mut game = Game::new(None, Rng::new(seed)).unwrap();
        game.sound.listen();
        let pile = Pile::new(open(&mut game));
        Self { game, pile, buf: Buffer::empty(Rect::new(0, 0, 80, 24)) }
    }

    fn tick(&mut self, dt: f32) {
        self.pile.tick(&mut self.game, dt);
        self.pile.draw(&self.game, &mut self.buf);
    }

    fn press(&mut self, code: KeyCode, with: KeyModifiers) {
        self.pile.key(KeyEvent::new(code, with), &mut self.game);
        self.tick(0.05);
    }

    fn cast(&mut self, code: &str) {
        for _ in 0..30 {
            self.press(KeyCode::Char('k'), KeyModifiers::CONTROL);
        }
        self.pile.paste(code.trim());
        self.press(KeyCode::Char('r'), KeyModifiers::CONTROL);
    }

    fn until(&mut self, noise: Noise) {
        let started = Instant::now();
        while !self.heard(noise) {
            assert!(started.elapsed() < Duration::from_secs(30), "never heard {noise:?}, only {:?}", self.game.sound.heard());
            self.tick(0.05);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn heard(&self, noise: Noise) -> bool {
        self.game.sound.heard().iter().any(|p| p.noise == noise)
    }

    fn voices(&self, mood: Mood) -> usize {
        self.game.sound.heard().iter().filter(|p| matches!(p.noise, Noise::Voice(_, m) if m == mood)).count()
    }

    fn screen(&self) -> String {
        self.buf.content.iter().map(|c| c.symbol()).collect()
    }
}

#[test]
fn a_fight_sounds_like_a_fight() {
    let mut ear = Ear::new(1, |game| screens::fight(game.floors[0].fights[0].clone(), game));
    let fight = ear.game.floors[0].fights[0].clone();
    ear.cast("fn strike(");
    ear.until(Noise::Fizzle);
    assert!(!ear.heard(Noise::Win));
    ear.cast(&fight.answer);
    // How it ends depends on who it is, so the test asks the same table as the game.
    let (_, last) = *noises(ending(&fight.sprite)).last().unwrap();
    ear.until(last.noise);
    for noise in [Noise::Cast, Noise::Right(0), Noise::Right(1), Noise::Spin, Noise::Win] {
        assert!(ear.heard(noise), "{noise:?} is missing in {:?}", ear.game.sound.heard());
    }
    for _ in 0..10 {
        ear.tick(0.05);
    }
    assert!(ear.voices(Mood::Ouch) > 0 && ear.voices(Mood::Bye) == 1);
}

#[test]
fn a_wrong_answer_and_a_crash_can_be_told_apart() {
    let mut ear = Ear::new(2, |game| screens::fight(game.floors[0].fights[0].clone(), game));
    ear.cast("fn strike(shell: i32) -> i32 { shell - 1 }");
    ear.until(Noise::Hurt);
    assert!(ear.heard(Noise::Wrong) && !ear.heard(Noise::Panic));
    ear.cast("fn strike(shell: i32) -> i32 { panic!(\"oh\") }");
    ear.until(Noise::Panic);
}

#[test]
fn a_new_error_is_put_in_a_jar_and_an_old_one_only_chirps() {
    let mut ear = Ear::new(5, |game| screens::fight(game.floors[0].fights[0].clone(), game));
    for jars in [1, 0] {
        ear.game.sound.listen();
        ear.cast("fn strike(shell: i32) -> i32 { sword }");
        ear.until(Noise::Fizzle);
        for _ in 0..160 {
            ear.tick(0.05);
        }
        let count = |noise| ear.game.sound.heard().iter().filter(|p| p.noise == noise).count();
        assert_eq!((count(Noise::Chirp), count(Noise::Clink)), (1, jars));
    }
}

#[test]
fn a_scrap_is_heard_to_its_end() {
    let mut ear = Ear::new(3, |game| {
        for rune in ["let", "mut", "for"] {
            game.learn(rune);
        }
        game.save.max_hp = 500;
        game.save.hp = 500;
        game.save.scraps_seen = 1;
        screens::scrap("shade", game)
    });
    for turn in 0..4000 {
        let key = [KeyCode::Char('1'), KeyCode::Char('3'), KeyCode::Char('4'), KeyCode::Enter][turn % 4];
        ear.press(key, KeyModifiers::NONE);
        if ear.heard(Noise::Win) {
            break;
        }
    }
    let (_, gives_up) = noises(ending("shade"))[0];
    for noise in [Noise::Hit, Noise::Spark, gives_up.noise, Noise::Win] {
        assert!(ear.heard(noise), "{noise:?} is missing");
    }
    assert!(ear.voices(Mood::Attack) > 0);
}

#[test]
fn f4_mutes_also_while_you_write() {
    let mut ear = Ear::new(4, |game| screens::fight(game.floors[0].fights[0].clone(), game));
    ear.tick(0.1);
    let before = ear.screen();
    assert!(ear.game.sound.settings.on);
    ear.press(KeyCode::F(4), KeyModifiers::NONE);
    assert!(!ear.game.sound.settings.on);
    assert!(ear.screen().contains("sound off"), "it says so for a moment");
    for _ in 0..40 {
        ear.tick(0.05);
    }
    assert!(!ear.screen().contains("sound off"));
    let code = |screen: &str| screen.matches("strike").count();
    assert_eq!(code(&ear.screen()), code(&before), "and nothing was typed");
    ear.press(KeyCode::F(4), KeyModifiers::NONE);
    assert!(ear.game.sound.settings.on);
}

/// What you set is kept, also when you start again from nothing.
#[test]
fn the_volume_is_remembered() {
    let folder = std::env::temp_dir().join(format!("rust-dungeon-sound-{}", std::process::id()));
    let start = || Game::new(Some(folder.join("save.json")), Rng::new(5)).unwrap();
    let mut game = start();
    game.sound.turn(-3);
    game.sound.toggle();
    let mut pile = Pile::new(Box::new(Title::default()));
    pile.tick(&mut game, 0.1);
    game.save = Default::default();
    let again = start();
    assert_eq!((again.sound.settings.on, again.sound.settings.volume), (false, game.sound.settings.volume));
    std::fs::remove_dir_all(folder).unwrap();
}

/// The loudest moment of a fight, with everything at once, still fits.
#[test]
fn a_whole_fight_is_neither_too_loud_nor_too_soft() {
    let mut ear = Ear::new(6, |game| screens::fight(game.floors[0].fights[0].clone(), game));
    let fight = ear.game.floors[0].fights[0].clone();
    ear.cast(&fight.answer);
    let (mut plays, mut airs, mut time) = (Vec::new(), Vec::new(), 0.0);
    let started = Instant::now();
    while !ear.heard(Noise::Win) || time < 2.0 {
        assert!(started.elapsed() < Duration::from_secs(30));
        let before = ear.game.sound.heard().len();
        ear.tick(1.0 / 30.0);
        // While the compiler thinks, no time passes in the recording.
        if ear.heard(Noise::Right(0)) {
            time += 1.0 / 30.0;
        }
        plays.extend(ear.game.sound.heard()[before..].iter().map(|p| (time, *p)));
        airs.push((time, ear.game.sound.in_the_air()));
        std::thread::sleep(Duration::from_millis(1));
    }
    let sound = rust_dungeon::sound::record(&plays, &airs, time + 1.0);
    let peak = sound.iter().flatten().fold(0.0_f32, |most, v| most.max(v.abs()));
    assert!((0.4..=1.0).contains(&peak), "{peak}");
    // And the music stays behind it.
    let music = rust_dungeon::sound::record(&[], &airs, time + 1.0);
    let music = music.iter().flatten().fold(0.0_f32, |most, v| most.max(v.abs()));
    assert!((0.05..peak * 0.7).contains(&music), "music {music}, all together {peak}");
}

/// Every place has its music, and the drums wait until your code runs.
#[test]
fn the_music_fits_the_place() {
    let mut ear = Ear::new(7, |_| Box::new(Title::default()));
    ear.tick(0.1);
    assert_eq!(ear.game.sound.in_the_air(), Some(Tune::Title.calm()));
    let mut ear = Ear::new(8, |game| screens::fight(game.floors[0].fights[0].clone(), game));
    ear.tick(0.1);
    let thinking = ear.game.sound.in_the_air().unwrap();
    assert_eq!(thinking, Tune::Fight(1).calm());
    // A menu on top doesn't stop it.
    let answer = ear.game.floors[0].fights[0].answer.clone();
    ear.cast(&answer);
    ear.until(Noise::Right(0));
    assert_eq!(ear.game.sound.in_the_air().unwrap(), Tune::Fight(1).lively());
    ear.until(Noise::Win);
    ear.tick(0.1);
    assert_eq!(ear.game.sound.in_the_air().unwrap(), thinking, "and it calms down again");
}

/// `F5` is for people who like the swords, but not the harp.
#[test]
fn f5_turns_off_the_music_alone() {
    let mut ear = Ear::new(9, |_| Box::new(Title::default()));
    ear.tick(0.1);
    ear.press(KeyCode::F(5), KeyModifiers::NONE);
    let settings = &ear.game.sound.settings;
    assert!(settings.on && !settings.music_on);
    assert!(ear.screen().contains("music off"), "it says so for a moment");
    // Everything off, and then somebody asks for music: then they want to hear it.
    ear.press(KeyCode::F(4), KeyModifiers::NONE);
    ear.press(KeyCode::F(5), KeyModifiers::NONE);
    let settings = &ear.game.sound.settings;
    assert!(settings.on && settings.music_on);
}

/// More than a minute of music for every place there is: never silent, never too loud, and no bar comes late.
#[test]
fn the_music_never_stops_by_itself() {
    let tunes = [Tune::Title, Tune::Fire, Tune::End, Tune::Floor(1), Tune::Floor(2), Tune::Floor(3), Tune::Floor(4), Tune::Floor(5), Tune::Floor(6), Tune::Fight(2), Tune::Boss(1)];
    std::thread::scope(|scope| {
        for tune in tunes {
            scope.spawn(move || {
                let sound = rust_dungeon::sound::record(&[], &[(0.0, Some(tune.lively()))], 80.0);
                let second = rust_dungeon::sound::RATE as usize;
                for (i, part) in sound.chunks(second).enumerate().skip(1) {
                    let loud = part.iter().flatten().fold(0.0_f32, |most, v| most.max(v.abs()));
                    assert!((0.004..0.75).contains(&loud), "{tune:?} is {loud} loud after {i} seconds");
                }
            });
        }
    });
}
