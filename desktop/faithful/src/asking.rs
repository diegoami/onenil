//! [designed: T202] The week's questions in the window: what each box says and which of the original's keys answer it.
//! The week waits on its own thread (`onenil_season::ask`) until the reply comes; a window that goes away leaves it the
//! headless reply.
//!
//! With the player's files the boxes are drawn as the original draws them, where that is read; without them, and for the
//! others, they are plain lines. The keys are the original's [confirmed: F625, F648, F624, F582].
use crate::controller::Key;
use crate::original_screen::Page;
use crate::player_panel::View;
use crate::week_boxes;
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_season::ask::{Question, Reply};
use onenil_season::week::human_contracts::Offer;
use onenil_season::TransferNews;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;

/// A question with the words its box says.
#[derive(Debug, Clone)]
pub struct Asked {
    pub question: Question,
    pub lines: Vec<String>,
    /// The box as the original draws it, for those drawn so far.
    pub page: Option<Page>,
    /// The player's files and the game as asked: the boxes beside the panel are drawn from them, anew after each key.
    pub source: Option<(Arc<Exe>, Arc<GuestWorld>)>,
}

/// The names of a question, as the game holds them when it is asked.
pub fn asked(question: &Question, world: &GuestWorld) -> Asked {
    let player = |id: u16| {
        let initial = char::from(world.u8(Region::Initials, usize::from(id)));
        format!("{initial} {}", world.league().surname(id))
    };
    let club = |id: u8| world.league().club_name(id);
    let human = |m: u8| {
        let held = world.u8(Region::HumanClubs, usize::from(m.clamp(1, 2)) - 1);
        club(held.max(1))
    };
    let lines = match question {
        Question::SaveSeason => {
            vec!["Do you want to save the full seasonal information? (Y/N)".into()]
        }
        Question::Offer {
            player: id,
            buyer,
            amount,
            contract,
        } => {
            let mut lines = vec![format!(
                "{} offer {amount} for {}.",
                club(*buyer),
                player(*id)
            )];
            lines.push(if *contract {
                "Do you agree to sell? (Y/N)".into()
            } else {
                "He has no contract and is leaving: a tribunal sets the fee. Press a key.".into()
            });
            lines
        }
        Question::ChairmanOverrules => vec!["Your chairman overrules you. Press any key.".into()],
        Question::JobAnnouncement { club: id, .. } => {
            vec![format!(
                "{} want you as their manager. Press Escape.",
                club(*id)
            )]
        }
        Question::Job { club: id, .. } => vec![
            format!("{} want you as their manager.", club(*id)),
            "Do you accept? (Y/N)".into(),
        ],
        Question::TenWeeks { player: id } => vec![
            format!("{} has ten weeks of his contract left.", player(*id)),
            "Do you want to offer him a new one? (Y/N)".into(),
        ],
        Question::Trial {
            player: id,
            offered,
            ..
        } => vec![
            format!(
                "The trial of {} is over: decide his basic wage.",
                player(*id)
            ),
            format!("Wage code {offered}: arrows change, Return offers, Esc releases him."),
        ],
        Question::KeepYouth { player: id } => vec![
            format!("{} is no longer a youth.", player(*id)),
            "Offer him a contract, or he leaves? (Y/N)".into(),
        ],
        Question::Contract { player: id, offer } => contract_lines(&player(*id), offer, 1),
        Question::ContractTold {
            player: id, said, ..
        } => vec![week_boxes::verdict(&player(*id), *said)],
        Question::ContractOver { agreed, .. } => vec![if *agreed {
            "The discussions have ended in agreement. Press a key.".into()
        } else {
            "The discussions have ended in disagreement. Press a key.".into()
        }],
        Question::YouthSigned { player: id, .. } => {
            vec![format!("{} accepts the wage. Press a key.", player(*id))]
        }
        Question::Debt { manager } => vec![
            format!("{}:", human(*manager)),
            "Your chairman has transfer-listed your entire squad.   Press ESC".into(),
        ],
        Question::Retiring { player: id } => vec![format!(
            "{} will retire at the end of this year. Press a key.",
            player(*id)
        )],
        Question::Retired { player: id } => {
            vec![format!("{} has retired. Press a key.", player(*id))]
        }
        Question::Dismissed { .. } => {
            vec!["You have been dismissed. Press any key.".into()]
        }
        Question::AssistantLeaves { from, to } => vec![format!(
            "{}: your assistant has joined {} : hit any key",
            club(*from),
            club(*to)
        )],
        Question::MonthAward => vec!["Manager of the month. Press any key.".into()],
        Question::StadiumReady { .. } => {
            vec!["The work on your stadium is finished.   Press ESC".into()]
        }
        Question::Statement { manager, .. } => {
            vec![format!(
                "{}: the week's statement. Press a key.",
                human(*manager)
            )]
        }
    };
    Asked {
        question: question.clone(),
        lines,
        page: None,
        source: None,
    }
}

/// [confirmed: F648 §4] row 25 of the debt notice: the manager's club on fifteen dashes, then the stored row `DS:2E6A`.
pub fn debt_page(exe: &Exe, club: &[u8]) -> Option<Page> {
    let mut page = Page::default();
    page.stored(exe, 0x2E6A)?;
    let dashes = exe.ds(0x0F10, 16)?;
    page.print(25, 1, dashes.get(1..1 + usize::from(dashes[0]))?, 9);
    page.print(25, 1, club, 0x0F);
    Some(page)
}

/// The statement of the manager `manager` with row 25 as `row` leaves it.
fn statement_at(
    exe: &Exe,
    world: &GuestWorld,
    manager: u8,
    row: Option<crate::cashflow::Row>,
) -> Option<Page> {
    let id = usize::from(world.u16(Region::State, 3 + 2 * usize::from(manager)));
    let entry = 11 * id;
    let length = usize::from(world.u8(Region::Names11, entry)).min(10);
    let name: Vec<u8> = (1..=length)
        .map(|k| world.u8(Region::Names11, entry + k))
        .collect();
    let mut bytes = world.to_save_bytes();
    bytes[Region::State.offset() + 4] = manager;
    let shown = onenil_campaign::world::World::new(bytes, world.league().clone()).ok()?;
    let mut page = crate::original_screen::statement(exe, &shown)?;
    if let Some(row) = row {
        // the staff's initials (`DS:DCD4`), not the players'
        let initial = world.u8(Region::Dcd4, id);
        crate::cashflow::draw(&mut page, exe, row, (initial, &name))?;
    }
    Some(page)
}

/// [confirmed: F649] the assistant's line: row 25 in attribute 3, centred on blanks. `left` is the human's club.
pub fn assistant_page(left: &str, joined: &str) -> Page {
    let text = format!("{left}: your assistant has joined {joined} : hit any key");
    let text: Vec<u8> = text.chars().map(|c| c as u8).collect();
    let mut page = Page::default();
    page.print(25, 1, &[b' '; 80], 3);
    page.print(25, 80usize.saturating_sub(text.len()) / 2 + 1, &text, 3);
    page
}

/// [confirmed: F625] the manager's leaving screen: two stored screens and nothing else.
pub fn dismissed_page(exe: &Exe) -> Option<Page> {
    let mut page = Page::default();
    page.stored(exe, 0x5212)?;
    page.stored(exe, 0x4EDA)?;
    Some(page)
}

/// Row 25 of `row` over `under`; the row alone when there is no screen to keep.
fn with_row_25(under: Option<Page>, row: Page) -> Page {
    let Some(mut page) = under else {
        return row;
    };
    let start = 24 * crate::original_screen::COLUMNS;
    page.0[start..].copy_from_slice(&row.0[start..]);
    page
}

impl Asked {
    /// [confirmed: F221, F625, F643] These questions change part of the working page.
    pub(crate) fn keep_page(&mut self, under: &Page, previous: Option<&Question>) {
        match &self.question {
            Question::Job { .. } | Question::JobAnnouncement { .. } | Question::MonthAward => {
                if let Some((exe, world)) = self.source.as_ref() {
                    let held = week_boxes::Held {
                        view: View::default(),
                        offer: None,
                        field: 1,
                        wage: 0,
                        refused: false,
                    };
                    self.page =
                        week_boxes::draw_on(under.clone(), exe, world, &self.question, &held);
                }
            }
            Question::ChairmanOverrules if matches!(previous, Some(Question::Offer { .. })) => {
                if let Some(row) = self.page.take() {
                    self.page = Some(with_row_25(Some(under.clone()), row));
                }
            }
            Question::Statement {
                manager,
                row: Some(_),
            }
            | Question::StadiumReady { manager }
                if matches!(previous, Some(Question::Statement { manager: old, .. }) if old == manager) =>
            {
                if let Some(row) = self.page.take() {
                    self.page = Some(with_row_25(Some(under.clone()), row));
                }
            }
            _ => {}
        }
    }
}

/// The original's box for `question`, when it is drawn. [designed] The rows the original leaves as they were are blank.
pub fn page(exe: &Exe, question: &Question, world: &GuestWorld) -> Option<Page> {
    page_over(exe, question, world, &onenil_season::ask::week_news())
}

/// What the window's week has drawn that may still stand under week 58's question, which writes row 25 alone.
#[derive(Debug, Default)]
pub struct Drawn {
    debt: Option<Page>,
    offer: Option<Page>,
}

impl Drawn {
    /// The screen the window shows for `question`, `news` being the week's transfer news.
    ///
    /// [confirmed: archaeology T714, noted in F523] above the question's row (`01EF:4E7E`) stands the last page the
    /// week's advance drew, the first of these that applies: a forced sale's page where the club is over the debt
    /// limit, the transfer news, the last offer for one of the human's players, the manager's cash flow. [designed]
    /// With no club and none of the first three the row stands alone: the original has the page from before the week.
    pub fn screen(
        &mut self,
        exe: &Exe,
        question: &Question,
        world: &GuestWorld,
        news: &[TransferNews],
    ) -> Option<Page> {
        let page = page_over(exe, question, world, news);
        match question {
            Question::Debt { .. } => self.debt = page.clone(),
            // the offer's screen is the player's panel beside the box
            Question::Offer { .. } => {
                self.keep_offer(exe, world, question, View::default());
            }
            Question::SaveSeason => {
                let manager = world.u8(Region::State, 4).clamp(1, 2);
                let club = world.u8(Region::HumanClubs, usize::from(manager) - 1);
                let under = self
                    .debt
                    .clone()
                    .or_else(|| (news.is_empty()).then(|| self.offer.clone()).flatten())
                    .or_else(|| {
                        (!news.is_empty() || club != 0)
                            .then(|| under(exe, question, world, news))
                            .flatten()
                    });
                return Some(with_row_25(under, page?));
            }
            _ => {}
        }
        page
    }

    pub(crate) fn keep_offer(
        &mut self,
        exe: &Exe,
        world: &GuestWorld,
        question: &Question,
        view: View,
    ) {
        let held = week_boxes::Held {
            view,
            offer: None,
            field: 1,
            wage: 0,
            refused: false,
        };
        self.offer = week_boxes::draw(exe, world, question, &held);
    }
}

/// [confirmed: F648 §4, F649; listing `01EF:4E0F`-`4E46`] the screen the week had last shown, under a notice which writes
/// its row 25 alone: for the debt notice the week's transfer news, else the manager's statement; for the assistant's line
/// the managers of the month, whose week it is. [designed] Week 58's question stands over the same, the news else the
/// statement of the manager of the turn: what the original has there (`01EF:4E7E`) is not read.
fn under(
    exe: &Exe,
    question: &Question,
    world: &GuestWorld,
    news: &[TransferNews],
) -> Option<Page> {
    let shown = |manager: u8| {
        let mut bytes = world.to_save_bytes();
        bytes[Region::State.offset() + 4] = manager;
        onenil_campaign::world::World::new(bytes, world.league().clone()).ok()
    };
    match question {
        Question::SaveSeason => {
            let manager = world.u8(Region::State, 4).clamp(1, 2);
            if news.is_empty() {
                crate::original_screen::statement(exe, &shown(manager)?)
            } else {
                crate::original_screen::transfer_news(exe, &shown(manager)?, news)
            }
        }
        Question::Debt { manager } if news.is_empty() => {
            crate::original_screen::statement(exe, &shown(*manager)?)
        }
        Question::Debt { manager } => {
            crate::original_screen::transfer_news(exe, &shown(*manager)?, news)
        }
        Question::AssistantLeaves { .. } => {
            let held = week_boxes::Held {
                view: View::Details,
                offer: None,
                field: 1,
                wage: 0,
                refused: false,
            };
            week_boxes::draw(exe, world, &Question::MonthAward, &held)
        }
        _ => None,
    }
}

/// [`page`] with the week's transfer news given.
pub fn page_over(
    exe: &Exe,
    question: &Question,
    world: &GuestWorld,
    news: &[TransferNews],
) -> Option<Page> {
    let bytes = |text: String| text.chars().map(|c| c as u8).collect::<Vec<u8>>();
    let club = |id: u8| world.league().club_name(id);
    match question {
        // [confirmed: F645 section 1] the row 25 alone
        Question::SaveSeason => {
            let mut page = Page::default();
            crate::history::question_row(&mut page);
            Some(page)
        }
        Question::Debt { manager } => {
            let at = usize::from((*manager).clamp(1, 2)) - 1;
            let held = world.u8(Region::HumanClubs, at).max(1);
            let row = debt_page(exe, &bytes(club(held)))?;
            Some(with_row_25(under(exe, question, world, news), row))
        }
        Question::AssistantLeaves { from, to } => Some(with_row_25(
            under(exe, question, world, news),
            assistant_page(&club(*from), &club(*to)),
        )),
        // [confirmed: F648 §1, `06E8:36CE`] The original's notice replaces only row 25 of the bid.
        Question::ChairmanOverrules => {
            let words = String::from_utf8(week_boxes::code_string(exe, 0x06E8, 0x36CE)?).ok()?;
            let mut page = Page::default();
            crate::original_screen::message_line(&mut page, &format!("{words} : hit any key"));
            Some(page)
        }
        Question::Dismissed { .. } => dismissed_page(exe),
        Question::StadiumReady { manager } => {
            // [confirmed: F643] the notice is row 25 of the statement the week showed (`06E8:0891`), as it was left
            statement_at(exe, world, *manager, Some(crate::cashflow::Row::Finished))
        }
        // [confirmed: F643] the week's statement, and what its row 25 shows after a key
        Question::Statement { manager, row } => statement_at(exe, world, *manager, *row),
        _ => None,
    }
}

/// [confirmed: F624 §1] the contract screen's five fields, the one in hand marked.
fn contract_lines(player: &str, offer: &Offer, field: u8) -> Vec<String> {
    let mark = |k: u8| if k == field { '>' } else { ' ' };
    vec![
        format!("Contract for {player}"),
        format!("{} Length: {} year(s)", mark(1), offer.length),
        format!("{} Wage code: {}", mark(2), offer.offered),
        format!(
            "{} Internationals allowed: {}",
            mark(3),
            if offer.clause { "yes" } else { "no" }
        ),
        format!("{} Signing fee: {}", mark(4), offer.fee),
        format!("{} Offer contract", mark(5)),
        "Arrows change, Return next (on the last: offers), Esc back.".into(),
    ]
}

/// The box on the screen, with what its keys have changed so far.
#[derive(Debug, Clone)]
pub struct Dialog {
    pub asked: Asked,
    /// The contract screen's field in hand (1 to 5) and its fields as the keys leave them.
    field: u8,
    offer: Option<Offer>,
    /// A youth's wage code as the arrows leave it.
    wage: u8,
    /// Which page the player's panel shows.
    view: View,
    /// The wage was refused: its message waits for a key.
    refused: bool,
    /// [confirmed: `DS:0CB2`] the signing fee's steps for the keys 5 to 12.
    steps: [i16; 8],
}

/// [confirmed: F582, F648] the original's code of a key that steps a field.
fn code(key: Key) -> Option<u8> {
    match key {
        Key::Up => Some(5),
        Key::Down => Some(6),
        Key::Left => Some(7),
        Key::Right => Some(8),
        Key::Home => Some(9),
        Key::End => Some(10),
        Key::PageUp => Some(11),
        Key::PageDown => Some(12),
        _ => None,
    }
}

/// [confirmed: F582 item 3] a field from 1 to `bound`: 5 and 7 lower, 6 and 8 raise, round the ends; 9 and 11 set 1, 10
/// and 12 the bound.
fn stepped(value: i32, bound: i32, code: u8) -> i32 {
    match code {
        5 | 7 => (value - 2).rem_euclid(bound) + 1,
        6 | 8 => value.rem_euclid(bound) + 1,
        9 | 11 => 1,
        _ => bound,
    }
}

/// The wage field, where 5 raises and 6 lowers.
fn wage_stepped(value: u8, code: u8) -> u8 {
    let code = match code {
        5 => 6,
        6 => 5,
        other => other,
    };
    stepped(i32::from(value), 255, code) as u8
}

impl Dialog {
    pub fn new(asked: Asked, exe: Option<&Exe>) -> Self {
        let steps = std::array::from_fn(|k| {
            exe.and_then(|exe| exe.ds(0x0CB2 + 2 * (k + 5), 2))
                .map_or(0, |b| i16::from_le_bytes([b[0], b[1]]))
        });
        let (offer, wage) = match &asked.question {
            Question::Contract { offer, .. } => (Some(offer.clone()), 0),
            Question::Trial { offered, .. } => (None, *offered),
            _ => (None, 0),
        };
        Self {
            asked,
            field: 1,
            offer,
            wage,
            view: View::default(),
            refused: false,
            steps,
        }
    }

    /// The same question asked again (a wage below the demand, a refused contract): the box goes on from what it was left.
    pub fn again(&mut self, asked: Asked) -> bool {
        let same = match (&self.asked.question, &asked.question) {
            (Question::Trial { player: a, .. }, Question::Trial { player: b, .. }) => a == b,
            _ => false,
        };
        if same {
            self.refused = true;
            if self.asked.lines.len() == 2 {
                self.asked.lines.push("Not enough : hit any key".into());
            }
        }
        same
    }

    /// [confirmed: F648 §1] An offer reads the player's panel without resetting it.
    pub(crate) fn keep_player_panel(&mut self, panel: Option<View>) {
        if let (Question::Offer { .. }, Some(view)) = (&self.asked.question, panel) {
            self.view = view;
        }
    }

    /// The last player panel seen in a weekly box, after its keys took effect.
    pub(crate) fn player_panel(&self) -> Option<View> {
        match self.asked.question {
            Question::Offer { .. }
            | Question::Trial { .. }
            | Question::KeepYouth { .. }
            | Question::TenWeeks { .. }
            | Question::Retiring { .. }
            | Question::Retired { .. }
            | Question::Contract { .. }
            | Question::ContractTold { offer: Some(_), .. }
            | Question::ContractOver { .. }
            | Question::YouthSigned { .. } => Some(self.view),
            _ => None,
        }
    }

    /// The box as the original draws it, as the keys have left it.
    pub fn page(&self) -> Option<Page> {
        if let Some(page) = self.asked.page.as_ref() {
            return Some(page.clone());
        }
        self.asked.source.as_ref().and_then(|(exe, world)| {
            let held = week_boxes::Held {
                view: self.view,
                offer: self.offer.as_ref(),
                field: self.field,
                wage: self.wage,
                refused: self.refused,
            };
            week_boxes::draw(exe, world, &self.asked.question, &held)
        })
    }

    /// The contract screen's offer as the keys leave it, and the field in hand (1 to 5).
    pub(crate) fn contract(&self) -> Option<(&Offer, u8)> {
        self.offer.as_ref().map(|offer| (offer, self.field))
    }

    /// The box's lines as they stand.
    pub fn lines(&self) -> Vec<String> {
        match (&self.asked.question, &self.offer) {
            (Question::Contract { .. }, Some(offer)) => {
                let title = self.asked.lines[0].trim_start_matches("Contract for ");
                contract_lines(title, offer, self.field)
            }
            (Question::Trial { .. }, _) => {
                let mut lines = self.asked.lines.clone();
                lines[1] = format!(
                    "Wage code {}: arrows change, Return offers, Esc releases him.",
                    self.wage
                );
                lines
            }
            _ => self.asked.lines.clone(),
        }
    }

    /// A key: the reply when it answers the box; `None` while the box stays.
    pub fn key(&mut self, key: Key) -> Option<Reply> {
        let yes = Some(Reply::Key(b'y'));
        let no = Some(Reply::Key(b'n'));
        let escape = Some(Reply::Key(0x1B));
        // [confirmed: F648 section 2] "hit any key": the key only takes the message away
        if std::mem::take(&mut self.refused) {
            self.asked.lines.truncate(2);
            return None;
        }
        // [confirmed: F648, F624] `INS` turns the panel of a box that stands beside it; the box stays
        let beside = matches!(
            self.asked.question,
            Question::Offer { .. }
                | Question::Trial { .. }
                | Question::KeepYouth { .. }
                | Question::TenWeeks { .. }
                | Question::Retiring { .. }
                | Question::Retired { .. }
                | Question::Contract { .. }
        );
        if beside && key == Key::Insert {
            self.view = self.view.other();
            return None;
        }
        match &self.asked.question {
            // [confirmed: F648 §1] without a contract every key sells; Insert only turns the panel
            Question::Offer {
                contract: false, ..
            } => Some(Reply::Key(b'\r')),
            Question::Offer { .. }
            | Question::TenWeeks { .. }
            | Question::KeepYouth { .. }
            | Question::SaveSeason => match key {
                Key::Y => yes,
                Key::N => no,
                Key::Escape => escape,
                _ => {
                    // [confirmed: F648 section 3] an ignored key draws the youth's box again on the panel's first page
                    if matches!(
                        self.asked.question,
                        Question::KeepYouth { .. } | Question::TenWeeks { .. }
                    ) {
                        self.view = View::default();
                    }
                    None
                }
            },
            // [confirmed: F625] only Y and N
            Question::Job { .. } => match key {
                Key::Y => yes,
                Key::N => no,
                _ => None,
            },
            // [confirmed: F648 §4, F643] only Esc closes the debt notice and the finished work's
            // [confirmed: F643] the statement takes one key, and `INS` opens the stadium work; `F5`'s print is not built
            Question::Statement { .. } => Some(Reply::Key(crate::cashflow::code(key))),
            Question::Debt { .. }
            | Question::StadiumReady { .. }
            | Question::JobAnnouncement { .. } => (key == Key::Escape).then_some(Reply::Key(0x1B)),
            Question::Retiring { .. }
            | Question::Retired { .. }
            | Question::Dismissed { .. }
            | Question::AssistantLeaves { .. }
            | Question::MonthAward => (key != Key::Insert).then_some(Reply::Key(0x1B)),
            // [confirmed: F624 section 1, F648 section 2] "hit any key", `INS` too
            Question::ContractTold { .. }
            | Question::ContractOver { .. }
            | Question::YouthSigned { .. }
            | Question::ChairmanOverrules => Some(Reply::Key(0x1B)),
            Question::Trial { .. } => match key {
                Key::Enter => Some(Reply::Wage(self.wage)),
                Key::Escape => Some(Reply::Leave),
                _ => {
                    if let Some(code) = code(key) {
                        self.wage = wage_stepped(self.wage, code);
                    }
                    None
                }
            },
            Question::Contract { .. } => self.contract_key(key),
        }
    }

    /// [confirmed: F624 §1, F582 items 2-3, F207 item 3]
    fn contract_key(&mut self, key: Key) -> Option<Reply> {
        let offer = self.offer.as_mut()?;
        match key {
            Key::Enter if self.field == 5 => return Some(Reply::Contract(offer.clone())),
            Key::Enter => self.field += 1,
            Key::Escape if self.field == 1 => return Some(Reply::Leave),
            Key::Escape => self.field -= 1,
            _ => {
                let code = code(key)?;
                match self.field {
                    1 => offer.length = stepped(offer.length, 4, code),
                    2 => offer.offered = wage_stepped(offer.offered, code),
                    3 => offer.clause = !offer.clause,
                    4 => {
                        let step = i32::from(self.steps[usize::from(code - 5)]);
                        offer.fee = offer.fee.saturating_add(step).clamp(0, 1_000_000);
                    }
                    _ => {}
                }
            }
        }
        None
    }
}

pub(crate) enum Message {
    Question(Asked, Option<View>),
    Page(crate::week_pages::Pending),
}

pub(crate) struct Answer {
    pub reply: Reply,
    pub panel: Option<View>,
}

/// The window's end of a week that waits for questions and pages.
pub(crate) struct Desk {
    pub messages: Receiver<Message>,
    pub replies: Sender<Answer>,
}
