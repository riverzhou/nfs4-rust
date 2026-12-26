//! Playable-demo front end: the screen flow from boot/title to the start grid.
//!
//! The flow follows the retail menu graph where the shipped menu definitions
//! (`DATA/MENUS/SETUP.MNU`, `MAIN.MNU`) and the observed front-end strings give
//! us evidence:
//!
//! ```text
//! SETUP.MNU      B01 "Single Player Arcade" nextmenu=main, exitprogram, ...
//!   -> "Select race type:" dialog  (dump dialog labels: Single Race, Hot
//!                                  Pursuit, Knockout, Tournament, Cancel)
//!   -> MAIN.MNU rows  (player car, location, difficulty, ... racenow)
//!   -> car showcase / track slide
//!   -> loading card -> grid countdown -> race -> results
//! ```
//!
//! Only the Single Race branch is implemented here (the demo scope). The other
//! main-menu/race-type rows stay visible and answer with a short notice so the
//! menu never silently pretends to work. The state machine is deliberately
//! independent of Vulkan: `Frontend` is pure UI state and unit-testable, while
//! so the `impl Engine` part at the bottom owns textures and drawing.

use super::*;
use nfs4_assets::fedata::Fedata;

/// The 22 selectable cars in retail `cars` list order (TEXT ids 2415..=2436,
/// i.e. car-catalog ids 0..=21; Knockout id 22 is the EA bonus and not in the
/// list). Names are the `sub_472590` catalog names (`R597_CAR_CATALOG_NAMES`).
/// The directory is the matching `DATA/CARS/<ID>` archive; it was matched by
/// the per-car `fedata.<LANG>` full name and is covered by a unit test below.
pub const RETAIL_CARS: [(&str, &str); 22] = [
    ("BMW5", "BMW M5"),
    ("BZ3R", "BMW Z3"),
    ("BCAM", "Bonus Chevrolet Camaro"),
    ("B911", "Bonus Porsche"),
    ("CCAM", "Chevrolet Camaro"),
    ("CCOR", "Chevrolet Corvette"),
    ("FM50", "Ferrari 550 Maranello"),
    ("FF50", "Ferrari F50"),
    ("JXKR", "Jaguar XKR"),
    ("ELNI", "La Niña"),
    ("LDIA", "Lamborghini Diablo SV"),
    ("MCF1", "McLaren F1 GTR"),
    ("MCLK", "Mercedes CLK-GTR"),
    ("MSLK", "Mercedes SLK 230"),
    ("PFIR", "Pontiac Firebird"),
    ("P911", "Porsche 911 Turbo"),
    ("PBMW", "Pursuit BMW M5"),
    ("PCAM", "Pursuit Camaro"),
    ("PCOR", "Pursuit Corvette"),
    ("PDIA", "Pursuit Diablo SV"),
    ("PELN", "Pursuit La Niña"),
    ("PP91", "Pursuit Porsche 911 Turbo"),
];

/// Track directory, default name, and `SLIDES/T{n}_00` index.
///
/// Directory order is the retail `0x5BA21C` track table (0=Hills ... 18=Empire);
/// names are TEXT ids 301..=319 (the `tracks` option list `[301..319]`). The
/// slide index is the retail `0x5BA1D0` table (`[1,0,4,5,2,3,6,...]` for the
/// first eight tracks was observed in memory; the remaining slide titles were
/// read from the decoded slide art).
pub const RETAIL_TRACKS: [(&str, &str, usize); 19] = [
    ("HILLS", "Celtic Ruins", 1),
    ("GERMANY", "Landstrasse", 0),
    ("COASTAL", "Dolphin Cove", 4),
    ("PARK", "Kindiak Park", 5),
    ("FRANCE", "Route Adonf", 2),
    ("UK", "Durham Road", 3),
    ("SNOWY", "Snowy Ridge", 6),
    ("GT1", "Raceway", 7),
    ("GT2", "Raceway 2", 8),
    ("GT3", "Raceway 3", 9),
    ("HOMETOWN", "Hometown", 10),
    ("REDROCK", "Redrock Ridge", 11),
    ("ATLANTIC", "Atlantica", 12),
    ("ROCKYPAS", "Rocky Pass", 13),
    ("COUNTRY", "Country Woods", 14),
    ("LOSTCANY", "Lost Canyons", 15),
    ("AQUATICA", "Aquatica", 16),
    ("SUMMIT", "Summit", 17),
    ("EMPIRE", "Empire City", 18),
];

/// Lap counts offered by the demo setup row (the retail `laps` list is not
/// pinned down in the dump evidence yet; 1..=8 keeps the row useful).
pub const LAP_CHOICES: [u32; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
/// Demo difficulty labels; value 1 is the normal/retail-like behaviour.
pub const DIFFICULTIES: [&str; 3] = ["Easy", "Normal", "Hard"];
/// Metres-per-second shift applied to the rivals' rubber-band target speed.
pub const DIFFICULTY_RIVAL_BONUS: [f32; 3] = [-4.0, 0.0, 4.0];

/// `SETUP.MNU` rows (B01 -> `main`, ...). Order is UI order; every label is the
/// retail localisation text. `enabled` marks the branches this demo implements.
pub const MAIN_MENU_ITEMS: [(&str, bool); 8] = [
    ("Single Player Arcade", true),
    ("Split Screen Arcade", false),
    ("Career Play", false),
    ("Connect Players", false),
    ("Load", false),
    ("Credits", false),
    ("Options", false),
    ("Exit Game", true),
];

/// The race-type dialog labels observed in the dialog dump (0x726C20..).
pub const RACE_TYPE_ITEMS: [(&str, bool); 5] = [
    ("Single Race", true),
    ("Hot Pursuit", false),
    ("Knockout", false),
    ("Tournament", false),
    ("Cancel", true),
];

pub const SETUP_ROWS: [&str; 6] = [
    "Player Car",
    "Location",
    "Laps",
    "Difficulty Level",
    "RACE",
    "Back",
];

pub const PAUSE_ITEMS: [&str; 3] = ["Continue", "Race Again", "Quit to Main Menu"];
pub const RESULT_ITEMS: [&str; 4] = ["Race Again", "Change Setup", "Main Menu", "Quit"];

#[derive(Clone, Debug, PartialEq)]
pub struct FrontendCar {
    pub dir: String,
    pub name: String,
    pub fedata: Fedata,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrontendTrack {
    pub dir: String,
    pub name: String,
    pub slide: usize,
}

#[derive(Clone, Debug, Default)]
pub struct FrontendCatalog {
    pub cars: Vec<FrontendCar>,
    pub tracks: Vec<FrontendTrack>,
}

/// Read a `.QFS` (QFS wrapper around one FSH archive) from the game data.
pub(crate) fn read_qfs_fsh(data: &GameData, archive: &str) -> Option<nfs4_assets::fsh::FshArchive> {
    let bytes = data.read(archive).ok()?;
    let raw = nfs4_vfs::decompress_qfs(&bytes).ok()?;
    nfs4_assets::fsh::parse(&raw).ok()
}

impl FrontendCatalog {
    /// Build the selection catalogs from the player's own installation:
    /// track names from `TEXT.<LANG>` (indices 301..=319) and each car's
    /// showcase blurb from `CAR.VIV:fedata.<LANG>`. Missing files fall back to
    /// the retail default names, so a compact install still reaches the grid.
    pub fn from_game(data: &GameData, language: &str) -> Self {
        let lang = language.trim().to_ascii_uppercase();
        let texts = data
            .read(&format!("DATA/TEXT/TEXT.{lang}"))
            .ok()
            .and_then(|b| nfs4_assets::text::parse(&b).ok());
        let tracks = RETAIL_TRACKS
            .iter()
            .enumerate()
            .map(|(i, &(dir, default, slide))| FrontendTrack {
                dir: dir.to_string(),
                name: texts
                    .as_ref()
                    .and_then(|t| t.get(301 + i))
                    .map(str::to_string)
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| default.to_string()),
                slide,
            })
            .collect();
        let lower = lang.to_ascii_lowercase();
        let cars = RETAIL_CARS
            .iter()
            .map(|&(dir, name)| {
                let archive = format!("DATA/CARS/{dir}/CAR.VIV");
                let mut fedata = data
                    .read_archive_member(&archive, &format!("fedata.{lower}"))
                    .ok()
                    .and_then(|b| nfs4_assets::fedata::parse(&b).ok());
                if fedata.is_none() && lower != "eng" {
                    // Some localisations (e.g. MET) have no per-car blurb in
                    // CAR.VIV: fall back to the English sheet rather than
                    // showing every car without its spec page.
                    fedata = data
                        .read_archive_member(&archive, "fedata.eng")
                        .ok()
                        .and_then(|b| nfs4_assets::fedata::parse(&b).ok());
                }
                FrontendCar {
                    dir: dir.to_string(),
                    name: name.to_string(),
                    fedata: fedata.unwrap_or_default(),
                }
            })
            .collect();
        Self { cars, tracks }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrontendScreen {
    Title,
    Main,
    RaceType,
    Setup,
    CarSelect,
    TrackSelect,
    Loading,
    Racing,
    Paused,
    Results,
}

impl FrontendScreen {
    /// True while the screen belongs to the front end (the race simulation
    /// must not tick). `Racing` is the one state that runs the normal engine.
    pub fn blocks_simulation(self) -> bool {
        !matches!(self, FrontendScreen::Racing)
    }

    pub fn name(self) -> &'static str {
        match self {
            FrontendScreen::Title => "title",
            FrontendScreen::Main => "main",
            FrontendScreen::RaceType => "race_type",
            FrontendScreen::Setup => "setup",
            FrontendScreen::CarSelect => "car_select",
            FrontendScreen::TrackSelect => "track_select",
            FrontendScreen::Loading => "loading",
            FrontendScreen::Racing => "racing",
            FrontendScreen::Paused => "paused",
            FrontendScreen::Results => "results",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrontendKey {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Cancel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RaceRequest {
    pub car: String,
    pub track: String,
    pub laps: u32,
    /// Index into [`DIFFICULTIES`] / [`DIFFICULTY_RIVAL_BONUS`].
    pub difficulty: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RaceSummary {
    pub position: u32,
    pub racers: u32,
    pub laps: u32,
    pub total_ticks: u32,
    pub best_ticks: Option<u32>,
    pub lap_ticks: Vec<u32>,
    pub track: String,
    pub car: String,
}

impl RaceSummary {
    /// Position in the classification at the moment the player crossed the
    /// finish line: every rival whose `laps * circuit + s` is ahead counts.
    pub fn from_race(
        race: &RaceState,
        rival_progress: &[(u32, f32)],
        circuit_len: f32,
        player_s: f32,
        track: &str,
        car: &str,
    ) -> Self {
        let total = circuit_len.max(1.0);
        let player_progress = (race.lap.saturating_sub(1)) as f32 * total + player_s;
        let ahead = rival_progress
            .iter()
            .filter(|&&(laps, s)| laps as f32 * total + s > player_progress)
            .count() as u32;
        let total_ticks = race.lap_times_ticks.iter().sum();
        let best_ticks = race.lap_times_ticks.iter().copied().min();
        Self {
            position: ahead + 1,
            racers: rival_progress.len() as u32 + 1,
            laps: race.laps,
            total_ticks,
            best_ticks,
            lap_ticks: race.lap_times_ticks.clone(),
            track: track.to_string(),
            car: car.to_string(),
        }
    }
}

/// `m:ss.cc` using the retail 1/64 s tick conversion (hundredths are
/// `100 * (ticks % 64) / 64`, truncated), matching the HUD formatter.
pub fn format_race_time(ticks: u32) -> String {
    let secs = ticks / 64;
    format!(
        "{}:{:02}.{:02}",
        secs / 60,
        secs % 60,
        (ticks % 64) * 100 / 64
    )
}

/// What the app has to do after a front-end key press.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrontendEvent {
    None,
    Quit,
    /// The front end wants to enter the grid; load this request first (the
    /// screen is already `Loading` so the app can present the card while the
    /// blocking track load runs).
    RaceRequested(RaceRequest),
}

/// Pure front-end state for the playable demo.
#[derive(Clone, Debug)]
pub struct Frontend {
    pub catalog: FrontendCatalog,
    pub screen: FrontendScreen,
    pub cursor: usize,
    /// Seconds since the title card appeared (fade / prompt timing).
    pub title_t: f32,
    /// Seconds in the car showcase (cycles the six slides).
    pub carousel_t: f32,
    /// Seconds since the results screen appeared.
    pub results_t: f32,
    /// Transient notice for menu rows that are not part of the demo.
    pub message: String,
    pub message_t: f32,
    pub car_index: usize,
    pub track_index: usize,
    /// Where the car/track selection started (restored by Esc).
    pub car_return: usize,
    pub track_return: usize,
    pub laps: u32,
    pub difficulty: u8,
    pub summary: Option<RaceSummary>,
    last_request: Option<RaceRequest>,
}

impl Frontend {
    pub fn new(catalog: FrontendCatalog) -> Self {
        let car_index = catalog
            .cars
            .iter()
            .position(|c| c.dir == "LDIA")
            .unwrap_or(0);
        let track_index = catalog
            .tracks
            .iter()
            .position(|t| t.dir == "HILLS")
            .unwrap_or(0);
        Self {
            catalog,
            screen: FrontendScreen::Title,
            cursor: 0,
            title_t: 0.0,
            carousel_t: 0.0,
            results_t: 0.0,
            message: String::new(),
            message_t: 0.0,
            car_index,
            track_index,
            car_return: car_index,
            track_return: track_index,
            laps: 2,
            difficulty: 1,
            summary: None,
            last_request: None,
        }
    }

    pub fn car(&self) -> Option<&FrontendCar> {
        self.catalog.cars.get(self.car_index)
    }

    pub fn track(&self) -> Option<&FrontendTrack> {
        self.catalog.tracks.get(self.track_index)
    }

    pub fn request(&self) -> RaceRequest {
        RaceRequest {
            car: self.car().map(|c| c.dir.clone()).unwrap_or_default(),
            track: self.track().map(|t| t.dir.clone()).unwrap_or_default(),
            laps: self.laps,
            difficulty: self.difficulty,
        }
    }

    pub fn last_request(&self) -> Option<&RaceRequest> {
        self.last_request.as_ref()
    }

    /// The app calls this after loading a `RaceRequested` request.
    pub fn begin_race(&mut self, request: RaceRequest) {
        self.last_request = Some(request);
        self.screen = FrontendScreen::Racing;
        self.cursor = 0;
        self.summary = None;
        self.message.clear();
        self.message_t = 0.0;
    }

    /// Called by the engine when the player crosses the finish line.
    pub fn finish_race(&mut self, summary: RaceSummary) -> bool {
        if self.screen != FrontendScreen::Racing {
            return false;
        }
        self.summary = Some(summary);
        self.screen = FrontendScreen::Results;
        self.cursor = 0;
        self.results_t = 0.0;
        self.message.clear();
        self.message_t = 0.0;
        true
    }

    pub fn pause(&mut self) {
        if self.screen == FrontendScreen::Racing {
            self.screen = FrontendScreen::Paused;
            self.cursor = 0;
        }
    }

    /// Value shown at the right of setup row `row` (empty for RACE / Back).
    pub(crate) fn setup_value(&self, row: usize) -> String {
        match row {
            0 => self.car().map(|c| c.name.clone()).unwrap_or_default(),
            1 => self.track().map(|t| t.name.clone()).unwrap_or_default(),
            2 => self.laps.to_string(),
            3 => DIFFICULTIES
                .get(self.difficulty as usize)
                .copied()
                .unwrap_or("Normal")
                .to_string(),
            _ => String::new(),
        }
    }

    /// Short one-line summary of the selected car from its fedata spec sheet.
    pub(crate) fn setup_car_summary(&self) -> String {
        let Some(c) = self.car() else {
            return String::new();
        };
        let f = &c.fedata;
        if !f.has_specs {
            return "No spec sheet for this car".to_string();
        }
        [f.power.as_str(), f.weight.as_str(), f.top_speed.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("  |  ")
    }

    fn notice(&mut self, text: impl Into<String>) {
        self.message = text.into();
        self.message_t = 3.0;
    }

    fn cycle_index(index: usize, len: usize, delta: isize) -> usize {
        if len == 0 {
            return 0;
        }
        ((index as isize + delta).rem_euclid(len as isize)) as usize
    }

    fn cycle(&mut self, key: FrontendKey) {
        let down = matches!(key, FrontendKey::Right | FrontendKey::Down);
        match self.screen {
            FrontendScreen::Setup => match self.cursor {
                0 => {
                    self.car_index = Self::cycle_index(
                        self.car_index,
                        self.catalog.cars.len(),
                        if down { 1 } else { -1 },
                    );
                    self.carousel_t = 0.0;
                }
                1 => {
                    self.track_index = Self::cycle_index(
                        self.track_index,
                        self.catalog.tracks.len(),
                        if down { 1 } else { -1 },
                    );
                }
                2 => {
                    let at = LAP_CHOICES
                        .iter()
                        .position(|&l| l == self.laps)
                        .unwrap_or(1);
                    self.laps = LAP_CHOICES
                        [Self::cycle_index(at, LAP_CHOICES.len(), if down { 1 } else { -1 })];
                }
                3 => {
                    self.difficulty = Self::cycle_index(
                        self.difficulty as usize,
                        DIFFICULTIES.len(),
                        if down { 1 } else { -1 },
                    ) as u8;
                }
                _ => {}
            },
            FrontendScreen::CarSelect => {
                self.car_index = Self::cycle_index(
                    self.car_index,
                    self.catalog.cars.len(),
                    if down { 1 } else { -1 },
                );
                self.carousel_t = 0.0;
            }
            FrontendScreen::TrackSelect => {
                self.track_index = Self::cycle_index(
                    self.track_index,
                    self.catalog.tracks.len(),
                    if down { 1 } else { -1 },
                );
            }
            _ => {}
        }
    }

    /// Advance timers. `dt` is clamped so a stalled frame cannot skip the
    /// carousel or expire a notice instantly.
    pub fn tick(&mut self, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        if self.message_t > 0.0 {
            self.message_t = (self.message_t - dt).max(0.0);
            if self.message_t == 0.0 {
                self.message.clear();
            }
        }
        match self.screen {
            FrontendScreen::Title => self.title_t += dt,
            FrontendScreen::CarSelect => self.carousel_t += dt,
            FrontendScreen::Results => self.results_t += dt,
            _ => {}
        }
    }

    /// One discrete key press (not a held driving key). Returns an action for
    /// the app when the front end cannot complete it on its own.
    pub fn key(&mut self, key: FrontendKey) -> FrontendEvent {
        use FrontendKey::*;
        match self.screen {
            FrontendScreen::Title => {
                if self.title_t >= 0.2 {
                    self.screen = FrontendScreen::Main;
                    self.cursor = 0;
                }
            }
            FrontendScreen::Main => match key {
                Up | Down => {
                    let len = MAIN_MENU_ITEMS.len();
                    self.cursor =
                        Self::cycle_index(self.cursor, len, if key == Down { 1 } else { -1 });
                }
                Confirm => match self.cursor {
                    0 => {
                        self.screen = FrontendScreen::RaceType;
                        self.cursor = 0;
                    }
                    7 => return FrontendEvent::Quit,
                    i => {
                        let label = MAIN_MENU_ITEMS[i].0;
                        self.notice(format!("{label} is not included in this demo"));
                    }
                },
                Cancel => {}
                _ => {}
            },
            FrontendScreen::RaceType => match key {
                Up | Down => {
                    let len = RACE_TYPE_ITEMS.len();
                    self.cursor =
                        Self::cycle_index(self.cursor, len, if key == Down { 1 } else { -1 });
                }
                Confirm => match self.cursor {
                    0 => {
                        self.screen = FrontendScreen::Setup;
                        self.cursor = 0;
                    }
                    4 => {
                        self.screen = FrontendScreen::Main;
                        self.cursor = 0;
                    }
                    i => {
                        let label = RACE_TYPE_ITEMS[i].0;
                        self.notice(format!("{label} is not included in this demo"));
                    }
                },
                Cancel => {
                    self.screen = FrontendScreen::Main;
                    self.cursor = 0;
                }
                _ => {}
            },
            FrontendScreen::Setup => match key {
                Up | Down => {
                    let len = SETUP_ROWS.len();
                    self.cursor =
                        Self::cycle_index(self.cursor, len, if key == Down { 1 } else { -1 });
                }
                Left | Right => self.cycle(key),
                Confirm => match self.cursor {
                    0 => {
                        self.car_return = self.car_index;
                        self.carousel_t = 0.0;
                        self.screen = FrontendScreen::CarSelect;
                    }
                    1 => {
                        self.track_return = self.track_index;
                        self.screen = FrontendScreen::TrackSelect;
                    }
                    2 | 3 => self.cycle(Right),
                    4 => {
                        let request = self.request();
                        self.last_request = Some(request.clone());
                        self.screen = FrontendScreen::Loading;
                        return FrontendEvent::RaceRequested(request);
                    }
                    5 => {
                        self.screen = FrontendScreen::Main;
                        self.cursor = 0;
                    }
                    _ => {}
                },
                Cancel => {
                    self.screen = FrontendScreen::Main;
                    self.cursor = 0;
                }
            },
            FrontendScreen::CarSelect => match key {
                Left | Up => self.cycle(Left),
                Right | Down => self.cycle(Right),
                Confirm => {
                    self.screen = FrontendScreen::Setup;
                    self.cursor = 0;
                }
                Cancel => {
                    self.car_index = self.car_return;
                    self.screen = FrontendScreen::Setup;
                    self.cursor = 0;
                }
            },
            FrontendScreen::TrackSelect => match key {
                Left | Up => self.cycle(Left),
                Right | Down => self.cycle(Right),
                Confirm => {
                    self.screen = FrontendScreen::Setup;
                    self.cursor = 1;
                }
                Cancel => {
                    self.track_index = self.track_return;
                    self.screen = FrontendScreen::Setup;
                    self.cursor = 1;
                }
            },
            FrontendScreen::Loading => {}
            FrontendScreen::Racing => {
                if key == Cancel {
                    self.pause();
                }
            }
            FrontendScreen::Paused => match key {
                Up | Down => {
                    self.cursor = Self::cycle_index(
                        self.cursor,
                        PAUSE_ITEMS.len(),
                        if key == Down { 1 } else { -1 },
                    );
                }
                Confirm => match self.cursor {
                    0 => {
                        self.screen = FrontendScreen::Racing;
                        self.cursor = 0;
                    }
                    1 => return self.restart_request(),
                    2 => {
                        self.screen = FrontendScreen::Main;
                        self.cursor = 0;
                    }
                    _ => {}
                },
                Cancel => {
                    self.screen = FrontendScreen::Racing;
                    self.cursor = 0;
                }
                _ => {}
            },
            FrontendScreen::Results => match key {
                Up | Down => {
                    self.cursor = Self::cycle_index(
                        self.cursor,
                        RESULT_ITEMS.len(),
                        if key == Down { 1 } else { -1 },
                    );
                }
                Confirm => match self.cursor {
                    0 => return self.restart_request(),
                    1 => {
                        self.screen = FrontendScreen::Setup;
                        self.cursor = 0;
                    }
                    2 => {
                        self.screen = FrontendScreen::Main;
                        self.cursor = 0;
                    }
                    3 => return FrontendEvent::Quit,
                    _ => {}
                },
                Cancel => {
                    self.screen = FrontendScreen::Main;
                    self.cursor = 0;
                }
                _ => {}
            },
        }
        FrontendEvent::None
    }

    fn restart_request(&mut self) -> FrontendEvent {
        let request = self.request();
        self.last_request = Some(request.clone());
        self.screen = FrontendScreen::Loading;
        self.cursor = 0;
        FrontendEvent::RaceRequested(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(dir: &str, name: &str) -> FrontendCar {
        FrontendCar {
            dir: dir.into(),
            name: name.into(),
            fedata: Fedata::default(),
        }
    }

    fn catalog() -> FrontendCatalog {
        FrontendCatalog {
            cars: vec![
                car("AAA", "Car A"),
                car("BBB", "Car B"),
                car("CCC", "Car C"),
            ],
            tracks: vec![
                FrontendTrack {
                    dir: "TRACK1".into(),
                    name: "Track One".into(),
                    slide: 0,
                },
                FrontendTrack {
                    dir: "TRACK2".into(),
                    name: "Track Two".into(),
                    slide: 1,
                },
            ],
        }
    }

    fn front() -> Frontend {
        let mut f = Frontend::new(catalog());
        // Put the test fixture on its first car/track instead of the LDIA/HILLS default.
        f.car_index = 0;
        f.track_index = 0;
        f
    }

    fn to_main(f: &mut Frontend) {
        f.tick(0.25);
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::Main);
    }

    fn to_setup(f: &mut Frontend) {
        to_main(f);
        assert_eq!(f.cursor, 0);
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None); // Single Player Arcade
        assert_eq!(f.screen, FrontendScreen::RaceType);
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None); // Single Race
        assert_eq!(f.screen, FrontendScreen::Setup);
        assert_eq!(f.cursor, 0);
    }

    #[test]
    fn title_waits_for_the_fade_then_goes_to_main() {
        let mut f = front();
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::Title, "too early");
        f.tick(0.25);
        assert_eq!(f.key(FrontendKey::Left), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::Main, "any key after the fade");
    }

    #[test]
    fn single_player_flow_reaches_a_race_request() {
        let mut f = front();
        to_setup(&mut f);
        // Setup row 0 = Player Car -> car showcase.
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::CarSelect);
        assert_eq!(f.key(FrontendKey::Right), FrontendEvent::None);
        assert_eq!(f.car_index, 1);
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::Setup);
        // Row 1 = Location -> track slide.
        assert_eq!(f.key(FrontendKey::Down), FrontendEvent::None);
        assert_eq!(f.cursor, 1);
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::TrackSelect);
        assert_eq!(f.key(FrontendKey::Left), FrontendEvent::None);
        assert_eq!(f.track_index, 1, "wrap-around to the last track");
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::Setup);
        assert_eq!(f.cursor, 1, "returns to the Location row");
        // Down x3 -> RACE row (index 4), Confirm.
        for _ in 0..3 {
            f.key(FrontendKey::Down);
        }
        assert_eq!(f.cursor, 4);
        let event = f.key(FrontendKey::Confirm);
        assert_eq!(f.screen, FrontendScreen::Loading);
        let FrontendEvent::RaceRequested(req) = event else {
            panic!("expected RaceRequested, got {event:?}");
        };
        assert_eq!(req.car, "BBB");
        assert_eq!(req.track, "TRACK2");
        assert_eq!(req.laps, 2);
        assert_eq!(req.difficulty, 1);
        assert_eq!(f.last_request(), Some(&req));
        // The app loads the request and tells the state machine.
        f.begin_race(req);
        assert_eq!(f.screen, FrontendScreen::Racing);
        assert!(f.screen.blocks_simulation() == false);
    }

    #[test]
    fn lap_and_difficulty_rows_wrap_their_value_lists() {
        let mut f = front();
        to_setup(&mut f);
        f.cursor = 2;
        assert_eq!(f.laps, 2);
        f.key(FrontendKey::Left);
        assert_eq!(f.laps, 1);
        f.key(FrontendKey::Left);
        assert_eq!(f.laps, 8, "wraps to the largest choice");
        f.key(FrontendKey::Right);
        assert_eq!(f.laps, 1);
        f.key(FrontendKey::Confirm);
        assert_eq!(f.laps, 2, "Confirm on the laps row steps forward");
        f.cursor = 3;
        f.key(FrontendKey::Right);
        assert_eq!(f.difficulty, 2);
        f.key(FrontendKey::Right);
        assert_eq!(f.difficulty, 0);
        f.key(FrontendKey::Left);
        assert_eq!(f.difficulty, 2);
    }

    #[test]
    fn unfinished_branches_say_so_and_do_not_navigate() {
        let mut f = front();
        to_main(&mut f);
        f.key(FrontendKey::Down); // Split Screen Arcade
        assert_eq!(f.cursor, 1);
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::Main);
        assert!(f.message.contains("not included in this demo"));
        assert!(f.message_t > 0.0);
        // The notice expires with the timer (tick clamps a large dt to 0.25).
        for _ in 0..14 {
            f.tick(0.25);
        }
        assert!(f.message.is_empty());
        // Race-type dialog: Hot Pursuit is out of scope too, Cancel goes back.
        f.key(FrontendKey::Up);
        f.key(FrontendKey::Confirm);
        f.key(FrontendKey::Confirm); // Single Race -> Setup
        f.key(FrontendKey::Cancel); // Setup -> Main
        f.key(FrontendKey::Confirm); // RaceType
        f.key(FrontendKey::Down);
        f.key(FrontendKey::Confirm);
        assert_eq!(f.screen, FrontendScreen::RaceType);
        assert!(f.message.contains("Hot Pursuit"));
        f.cursor = 4;
        f.key(FrontendKey::Confirm);
        assert_eq!(f.screen, FrontendScreen::Main);
    }

    #[test]
    fn cancel_in_the_showcase_restores_the_previous_choice() {
        let mut f = front();
        to_setup(&mut f);
        f.key(FrontendKey::Confirm);
        f.key(FrontendKey::Right);
        f.key(FrontendKey::Right);
        assert_eq!(f.car_index, 2);
        f.key(FrontendKey::Cancel);
        assert_eq!(f.screen, FrontendScreen::Setup);
        assert_eq!(f.car_index, 0, "Esc restores the committed car");
        // Same for the track slide screen.
        f.cursor = 1;
        f.key(FrontendKey::Confirm);
        f.key(FrontendKey::Right);
        assert_eq!(f.track_index, 1);
        f.key(FrontendKey::Cancel);
        assert_eq!(f.screen, FrontendScreen::Setup);
        assert_eq!(f.track_index, 0);
        assert_eq!(f.cursor, 1);
    }

    #[test]
    fn setup_back_and_race_dialog_cancel_return_towards_main() {
        let mut f = front();
        to_setup(&mut f);
        f.cursor = 5;
        f.key(FrontendKey::Confirm);
        assert_eq!(f.screen, FrontendScreen::Main);
        f.key(FrontendKey::Confirm);
        f.key(FrontendKey::Confirm);
        assert_eq!(f.screen, FrontendScreen::Setup);
        f.key(FrontendKey::Cancel);
        assert_eq!(f.screen, FrontendScreen::Main);
        f.key(FrontendKey::Down); // Split Screen
        f.key(FrontendKey::Down); // Career
        f.key(FrontendKey::Down); // Connect
        f.key(FrontendKey::Down); // Load
        f.key(FrontendKey::Down); // Credits
        f.key(FrontendKey::Down); // Options
        f.key(FrontendKey::Down); // Exit Game
        assert_eq!(f.cursor, 7);
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::Quit);
    }

    #[test]
    fn cancel_in_a_race_pauses_and_resumes() {
        let mut f = front();
        to_setup(&mut f);
        f.cursor = 4;
        let FrontendEvent::RaceRequested(req) = f.key(FrontendKey::Confirm) else {
            panic!("no race request");
        };
        f.begin_race(req.clone());
        assert!(!f.screen.blocks_simulation());
        // Esc in a race pauses; simulation is blocked while paused.
        f.key(FrontendKey::Cancel);
        assert_eq!(f.screen, FrontendScreen::Paused);
        assert!(f.screen.blocks_simulation());
        // Confirm on "Continue" resumes.
        f.key(FrontendKey::Confirm);
        assert_eq!(f.screen, FrontendScreen::Racing);
        // "Race Again" requests the same grid again.
        f.key(FrontendKey::Cancel);
        f.key(FrontendKey::Down);
        let FrontendEvent::RaceRequested(again) = f.key(FrontendKey::Confirm) else {
            panic!("no restart request");
        };
        assert_eq!(again, req);
        assert_eq!(f.screen, FrontendScreen::Loading);
        // "Quit to Main Menu" from the pause dialog.
        f.begin_race(again);
        f.key(FrontendKey::Cancel);
        f.cursor = 2;
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::Main);
    }

    #[test]
    fn results_offer_restart_setup_main_and_quit() {
        let mut f = front();
        to_setup(&mut f);
        f.cursor = 4;
        let FrontendEvent::RaceRequested(req) = f.key(FrontendKey::Confirm) else {
            panic!("no race request");
        };
        f.begin_race(req.clone());
        let summary = RaceSummary {
            position: 3,
            racers: 8,
            laps: 2,
            total_ticks: 6000,
            best_ticks: Some(2900),
            lap_ticks: vec![2900, 3100],
            track: "Track One".into(),
            car: "Car A".into(),
        };
        assert!(f.finish_race(summary.clone()));
        assert_eq!(f.screen, FrontendScreen::Results);
        assert_eq!(f.summary, Some(summary.clone()));

        // Race Again -> same request.
        let FrontendEvent::RaceRequested(again) = f.key(FrontendKey::Confirm) else {
            panic!("no race request from results");
        };
        assert_eq!(again, req);
        assert_eq!(f.screen, FrontendScreen::Loading);
        f.begin_race(again);
        assert!(f.finish_race(summary.clone()));
        // Change Setup.
        f.key(FrontendKey::Down);
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::Setup);

        // Main Menu from the results rows.
        f.cursor = 4;
        let FrontendEvent::RaceRequested(req3) = f.key(FrontendKey::Confirm) else {
            panic!("no request");
        };
        f.begin_race(req3);
        assert!(f.finish_race(summary.clone()));
        f.cursor = 2;
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::None);
        assert_eq!(f.screen, FrontendScreen::Main);

        // Quit from the results rows.
        f.key(FrontendKey::Confirm); // Single Player Arcade -> RaceType
        f.key(FrontendKey::Confirm); // Single Race -> Setup
        f.cursor = 4;
        let FrontendEvent::RaceRequested(req4) = f.key(FrontendKey::Confirm) else {
            panic!("no request");
        };
        f.begin_race(req4);
        assert!(f.finish_race(summary));
        f.cursor = 3;
        assert_eq!(f.key(FrontendKey::Confirm), FrontendEvent::Quit);
    }

    #[test]
    fn race_time_formatter_matches_the_hud_rule() {
        assert_eq!(format_race_time(0), "0:00.00");
        assert_eq!(format_race_time(64), "0:01.00");
        assert_eq!(format_race_time(5964), "1:33.18");
        assert_eq!(format_race_time(6006), "1:33.84");
        assert_eq!(format_race_time(6064), "1:34.75");
    }

    #[test]
    fn summary_position_counts_rivals_ahead_by_total_progress() {
        let race = RaceState {
            lap: 3,
            laps: 2,
            lap_times_ticks: vec![3200, 3100],
            ..RaceState::default()
        };
        // player progress = (3-1)*1000 + 50; one rival is behind (1900), one
        // is just behind (2040) and one is just ahead (2060).
        let rivals = [(2, 40.0), (1, 900.0), (2, 60.0)];
        let summary = RaceSummary::from_race(&race, &rivals, 1000.0, 50.0, "T", "C");
        assert_eq!(summary.position, 2);
        assert_eq!(summary.racers, 4);
        assert_eq!(summary.total_ticks, 6300);
        assert_eq!(summary.best_ticks, Some(3100));
    }

    #[test]
    fn retail_catalog_matches_the_documented_retail_lists() {
        assert_eq!(RETAIL_CARS.len(), 22, "retail `cars` list has 22 ids");
        assert_eq!(RETAIL_TRACKS.len(), 19, "retail `tracks` list has 19 ids");
        // The first eight slide indices equal the dumped 0x5BA1D0 table.
        let slides: Vec<usize> = RETAIL_TRACKS.iter().map(|t| t.2).collect();
        // The first eight equal the dumped 0x5BA1D0 table; the full 19 were
        // read from the decoded slide titles (T0 Landstrasse ... T18 Empire).
        assert_eq!(
            slides,
            [1, 0, 4, 5, 2, 3, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18]
        );
        // Every track has a distinct directory and slide, and all slides cover 0..19.
        let mut dirs: Vec<&str> = RETAIL_TRACKS.iter().map(|t| t.0).collect();
        dirs.sort_unstable();
        dirs.dedup();
        assert_eq!(dirs.len(), 19);
        let mut used: Vec<usize> = RETAIL_TRACKS.iter().map(|t| t.2).collect();
        used.sort_unstable();
        assert_eq!(used, (0..19).collect::<Vec<_>>());
        let mut car_dirs: Vec<&str> = RETAIL_CARS.iter().map(|c| c.0).collect();
        car_dirs.sort_unstable();
        car_dirs.dedup();
        assert_eq!(car_dirs.len(), 22);
        assert_eq!(RETAIL_CARS[10], ("LDIA", "Lamborghini Diablo SV"));
        assert_eq!(RETAIL_TRACKS[0], ("HILLS", "Celtic Ruins", 1));
    }
}
