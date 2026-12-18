//! Ce que dit son joueur de son corps, en plus de sa pose : la place du décor qu'il a prise (`acts::POSTED`, pour sa copie
//! au-delà du corps copié), et hors du sol, l'échelle ou le parachute (`acts::LADDER`, `acts::parachute`). Le rail mène alors
//! aussi la hauteur de la marionnette, sans remise en place pour la hauteur ; au-delà de la portée du corps copié, le jeu joue le
//! geste par sa tâche (`TASK_CLIMB_LADDER`, `TASK_SKY_DIVE`, `TASK_PARACHUTE`). Ici, les décisions seules : la marionnette et
//! l'envoyeur lisent et donnent au jeu.

use macca_sync::acts;
use macca_sync::flags::CLIMB;

/// Une échelle dite vaut pour la montée en cours, ou pour une qui commence dans ce délai.
const LADDER_TOLD_MS: u64 = 3000;
/// La tâche du jeu est vérifiée ce temps après l'ordre.
const CHECK_MS: u64 = 300;
/// Menée par sa tâche, la copie est remise à sa pose au-delà de ça : sur l'échelle (1,5 m) ; en l'air, la voile l'emporte à sa
/// façon.
const LADDER_SLACK_M: f32 = 1.5;
const SKY_SLACK_M: f32 = 3.0;
/// Sur son rail en l'air, remise à sa pose au-delà de ça (une annonce arrivée tard, un rail lâché).
pub const AIR_PLACE_M: f32 = 6.0;
/// En l'air, une pose plus rapide que ça au sol est un bond (à pied : `driver::PACE_MAX`).
pub const AIR_PACE_MAX: f32 = 60.0;
/// L'envoyeur : l'état du parachute relu au plus souvent que ça, l'échelle et le parachute redits ainsi.
const SKY_READ_MS: u64 = 100;
const SAY_AGAIN_MS: u64 = 1000;
/// Ma place du décor relue au plus souvent que ça, à l'arrêt.
const POST_READ_MS: u64 = 250;

/// L'état du parachute, tel que le dit le jeu (`GET_PED_PARACHUTE_STATE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Free,
    Opening,
    Open,
    Landing,
}

impl Sky {
    pub fn from_state(state: u8) -> Sky {
        match state {
            0 => Sky::Free,
            1 => Sky::Opening,
            2 => Sky::Open,
            _ => Sky::Landing,
        }
    }
}

/// Ce que la marionnette donne au jeu à ce passage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    None,
    /// Posée à sa pose, puis la tâche de l'échelle.
    Ladder,
    /// La chute libre.
    SkyDive,
    /// La voile ouverte.
    Parachute,
    /// Le geste du jeu est fini : ses tâches retirées, la marche reprend.
    Clear,
}

/// Comment elle suit sa pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lead {
    /// Comme à pied.
    Ground,
    /// Son rail mène aussi sa hauteur.
    Aloft,
    /// La tâche du jeu la mène ; remise à sa pose au-delà de tant de mètres.
    Task(f32),
}

#[derive(Clone, Copy, Debug)]
struct Task {
    order: Order,
    at_ms: u64,
    /// Vérifiée : le jeu l'a prise ou non.
    took: Option<bool>,
}

/// L'échelle et le parachute d'une marionnette.
#[derive(Debug, Default)]
pub struct Air {
    ladder_told: Option<u64>,
    sky: Option<Sky>,
    /// La fin du parachute dite : elle vaut quand les poses montrées l'atteignent.
    sky_end: Option<u64>,
    /// La montée à l'échelle en cours dans les poses montrées, depuis quand.
    climbing: Option<u64>,
    task: Option<Task>,
}

/// `MACCA_PUPPET_SKY=tasks` : les tâches du parachute aussi quand le corps est copié (la voile se voit-elle sans elles ?).
fn tasks_always() -> bool {
    static ALWAYS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ALWAYS.get_or_init(|| std::env::var("MACCA_PUPPET_SKY").is_ok_and(|v| v.trim() == "tasks"))
}

impl Air {
    /// Un geste de son joueur (`EntityMessage::Act`) ; faux : ni l'échelle ni le parachute.
    pub fn tell(&mut self, act: u8, now_ms: u64) -> bool {
        match act {
            acts::LADDER => self.ladder_told = Some(now_ms),
            acts::LADDER_OFF => self.ladder_told = None,
            _ => match acts::parachute_state(act) {
                Some(Some(state)) => (self.sky, self.sky_end) = (Some(Sky::from_state(state)), None),
                Some(None) => {
                    if self.sky.is_some() {
                        self.sky_end.get_or_insert(now_ms);
                    }
                }
                None => return false,
            },
        }
        true
    }

    /// Hors du sol : son rail mène la hauteur ou sa tâche la porte ; ni marche ni remise en place pour la hauteur.
    pub fn aloft(&self) -> bool {
        self.climbing.is_some() || self.sky.is_some()
    }

    /// Sur l'échelle, d'après les poses montrées : le franchissement ordinaire n'a pas lieu.
    pub fn on_ladder(&self) -> bool {
        self.climbing.is_some()
    }

    /// Une bonne vitesse de chemin au sol : plus vite en l'air.
    pub fn pace_max(&self) -> Option<f32> {
        self.sky.is_some().then_some(AIR_PACE_MAX)
    }

    /// À chaque passage. `flags` : ceux de la pose montrée ; `copied` : son corps copié se voit ; `lag_ms` : le retard des poses
    /// montrées sur les dernières reçues ; `took` : le jeu a-t-il pris cette tâche (lu une fois, CHECK_MS après l'ordre).
    pub fn step(&mut self, flags: u8, copied: bool, lag_ms: u64, now_ms: u64, took: impl FnOnce(Order) -> bool) -> (Order, Lead) {
        // Le parachute fini se voit quand les poses montrées y arrivent.
        if self.sky_end.is_some_and(|at| now_ms >= at + lag_ms) {
            (self.sky, self.sky_end) = (None, None);
        }
        let climb = flags & CLIMB != 0;
        if self.climbing.is_some() && !climb {
            (self.climbing, self.ladder_told) = (None, None);
        }
        if self.climbing.is_none() && self.ladder_told.is_some_and(|t| now_ms > t + LADDER_TOLD_MS) {
            self.ladder_told = None;
        }
        if climb && self.climbing.is_none() && self.ladder_told.is_some() {
            self.climbing = Some(now_ms);
        }
        let wanted = if let Some(sky) = self.sky {
            match sky {
                _ if copied && !tasks_always() && self.task.is_none() => Order::None,
                Sky::Free => Order::SkyDive,
                Sky::Opening | Sky::Open | Sky::Landing => Order::Parachute,
            }
        } else if self.climbing.is_some() {
            if copied && self.task.is_none() { Order::None } else { Order::Ladder }
        } else {
            Order::None
        };
        // Une tâche donnée reste jusqu'à la fin du geste, même si le corps copié revient entre-temps.
        let order = match (wanted, self.task) {
            (Order::None, Some(_)) if !self.aloft() => {
                self.task = None;
                Order::Clear
            }
            (Order::None, _) => Order::None,
            (w, Some(t)) if t.order == w || (w == Order::SkyDive && t.order == Order::Parachute) => Order::None,
            (w, _) => {
                self.task = Some(Task { order: w, at_ms: now_ms, took: None });
                w
            }
        };
        if let Some(t) = self.task.as_mut().filter(|t| t.took.is_none() && now_ms >= t.at_ms + CHECK_MS) {
            t.took = Some(took(t.order));
        }
        let lead = match self.task {
            _ if !self.aloft() => Lead::Ground,
            // Pas prise : son rail la mène quand même, en hauteur.
            Some(Task { took: Some(false), .. }) | None => Lead::Aloft,
            Some(Task { order: Order::Ladder, .. }) => Lead::Task(LADDER_SLACK_M),
            Some(_) => Lead::Task(SKY_SLACK_M),
        };
        (order, lead)
    }

    /// La copie refaite : plus de tâche en cours.
    pub fn recreated(&mut self) {
        (self.task, self.climbing) = (None, None);
    }
}

/// Pour le journal.
pub fn describe(act: u8) -> &'static str {
    match (act, acts::parachute_state(act)) {
        (acts::LADDER, _) => "je suis sur une échelle",
        (acts::LADDER_OFF, _) => "je quitte l'échelle",
        (acts::POSTED, _) => "j'ai pris une place du décor",
        (acts::POSTED_OFF, _) => "je quitte ma place du décor",
        (_, Some(Some(0))) => "je suis en chute libre",
        (_, Some(Some(1 | 2))) => "mon parachute est ouvert",
        (_, Some(Some(_))) => "j'atterris en parachute",
        (_, Some(None)) => "mon parachute est fini",
        _ => "?",
    }
}

/// L'envoyeur : ce que je dis de moi (l'échelle, le parachute, une place du décor).
#[derive(Debug, Default)]
pub struct Teller {
    said: (bool, Option<u8>),
    before: (bool, Option<u8>),
    said_ms: u64,
    read_ms: u64,
    sky: Option<u8>,
    /// Le dernier geste rendu change quelque chose (pas une redite).
    change: bool,
    /// Ma place du décor : relue toutes les POST_READ_MS à l'arrêt ; dite, redite, et quand.
    post_read_ms: u64,
    posted: bool,
    post_said: (bool, bool),
    post_said_ms: u64,
}

impl Teller {
    /// Faut-il relire l'état du parachute à ce passage ?
    pub fn read_sky(&mut self, now_ms: u64) -> bool {
        let due = self.sky.is_some() || now_ms >= self.read_ms + SKY_READ_MS;
        if due {
            self.read_ms = now_ms;
        }
        due
    }

    /// `ladder` : je suis sur une échelle ; `sky` : l'état de mon parachute (relu, ou `None` s'il n'a pas été relu : l'ancien
    /// tient). Rend le geste à dire : un changement d'abord, sinon l'état en cours redit chaque seconde.
    pub fn tell(&mut self, ladder: bool, sky: Option<Option<u8>>, now_ms: u64) -> Option<u8> {
        if let Some(read) = sky {
            self.sky = read;
        }
        self.before = self.said;
        self.change = true;
        let act = if self.sky != self.said.1 {
            self.said.1 = self.sky;
            acts::parachute(self.sky)
        } else if ladder != self.said.0 {
            self.said.0 = ladder;
            if ladder { acts::LADDER } else { acts::LADDER_OFF }
        } else if (ladder || self.sky.is_some()) && now_ms >= self.said_ms + SAY_AGAIN_MS {
            self.change = false;
            self.sky.map_or(acts::LADDER, |s| acts::parachute(Some(s)))
        } else {
            return None;
        };
        self.said_ms = now_ms;
        Some(act)
    }

    /// Le dernier geste rendu par [`Teller::tell`] change quelque chose : à noter au journal.
    pub fn changed(&self) -> bool {
        self.change
    }

    /// Faut-il relire ma place du décor à ce passage ? Seulement à l'arrêt, sans geste.
    pub fn read_post(&mut self, still: bool, now_ms: u64) -> bool {
        if !still {
            self.posted = false;
            return false;
        }
        let due = now_ms >= self.post_read_ms + POST_READ_MS;
        if due {
            self.post_read_ms = now_ms;
        }
        due
    }

    /// `posted` : relue à ce passage (`None` : pas relue, l'ancienne tient, sauf en marche). Rend le geste à dire : le changement,
    /// sinon la place redite chaque seconde ; faux à l'envoi : `retry_post`.
    pub fn tell_post(&mut self, posted: Option<bool>, now_ms: u64) -> Option<u8> {
        if let Some(read) = posted {
            self.posted = read;
        }
        self.post_said.1 = self.post_said.0;
        if self.posted != self.post_said.0 {
            self.post_said.0 = self.posted;
        } else if !(self.posted && now_ms >= self.post_said_ms + SAY_AGAIN_MS) {
            return None;
        }
        self.post_said_ms = now_ms;
        Some(if self.posted { acts::POSTED } else { acts::POSTED_OFF })
    }

    pub fn retry_post(&mut self) {
        (self.post_said.0, self.post_said_ms) = (self.post_said.1, 0);
    }

    /// Le dernier geste rendu par [`Teller::tell_post`] change quelque chose : à noter au journal.
    pub fn post_changed(&self) -> bool {
        self.post_said.0 != self.post_said.1
    }

    /// Le dernier geste n'est pas parti : il sera redit au passage suivant.
    pub fn retry(&mut self) {
        (self.said, self.said_ms) = (self.before, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn air() -> Air {
        Air::default()
    }

    #[test]
    fn a_told_ladder_makes_the_next_climb_a_ladder_and_ends_with_it() {
        let mut a = air();
        assert!(a.tell(acts::LADDER, 0));
        // Pas encore montée dans les poses montrées : rien.
        assert_eq!(a.step(0, true, 250, 100, |_| true), (Order::None, Lead::Ground));
        // Corps copié : le rail la mène en hauteur, sans tâche.
        assert_eq!(a.step(CLIMB, true, 250, 250, |_| true), (Order::None, Lead::Aloft));
        assert!(a.on_ladder() && a.aloft());
        // Redite pendant la montée : rien ne change.
        a.tell(acts::LADDER, 1000);
        assert_eq!(a.step(CLIMB, true, 250, 1250, |_| true), (Order::None, Lead::Aloft));
        // Les poses montrées descendent de l'échelle : fini, et la suivante n'en est plus une.
        assert_eq!(a.step(0, true, 250, 1500, |_| true), (Order::None, Lead::Ground));
        assert_eq!(a.step(CLIMB, true, 250, 1600, |_| true), (Order::None, Lead::Ground));
        assert!(!a.on_ladder());
    }

    #[test]
    fn an_old_ladder_announcement_or_its_end_leaves_the_next_vault_alone() {
        let mut a = air();
        a.tell(acts::LADDER, 0);
        assert_eq!(a.step(CLIMB, true, 250, LADDER_TOLD_MS + 1, |_| true).1, Lead::Ground, "trop vieille");
        let mut a = air();
        a.tell(acts::LADDER, 0);
        a.tell(acts::LADDER_OFF, 100);
        assert_eq!(a.step(CLIMB, true, 250, 200, |_| true).1, Lead::Ground);
        // Dite après le début de la montée montrée (un message en retard) : elle vaut encore.
        let mut a = air();
        assert_eq!(a.step(CLIMB, true, 250, 0, |_| true).1, Lead::Ground);
        a.tell(acts::LADDER, 50);
        assert_eq!(a.step(CLIMB, true, 250, 60, |_| true).1, Lead::Aloft);
    }

    #[test]
    fn far_away_the_ladder_is_the_games_task_and_its_failure_falls_back_on_the_rail() {
        let mut a = air();
        a.tell(acts::LADDER, 0);
        assert_eq!(a.step(CLIMB, false, 250, 100, |_| unreachable!()), (Order::Ladder, Lead::Task(LADDER_SLACK_M)));
        // Pas redonnée ; vérifiée une fois après CHECK_MS.
        assert_eq!(a.step(CLIMB, false, 250, 200, |_| unreachable!()), (Order::None, Lead::Task(LADDER_SLACK_M)));
        assert_eq!(a.step(CLIMB, false, 250, 100 + CHECK_MS, |o| { assert_eq!(o, Order::Ladder); false }), (Order::None, Lead::Aloft));
        assert_eq!(a.step(CLIMB, false, 250, 120 + CHECK_MS, |_| unreachable!("une fois")), (Order::None, Lead::Aloft));
        // Le corps copié revient en route : la tâche donnée reste jusqu'au bout.
        assert_eq!(a.step(CLIMB, true, 250, 600, |_| unreachable!()), (Order::None, Lead::Aloft));
        // En haut : la tâche retirée, la marche reprend.
        assert_eq!(a.step(0, true, 250, 700, |_| unreachable!()), (Order::Clear, Lead::Ground));
        assert_eq!(a.step(0, true, 250, 800, |_| unreachable!()), (Order::None, Lead::Ground));
    }

    #[test]
    fn the_parachute_is_led_in_height_near_and_by_its_tasks_far() {
        // Près : le rail en hauteur, aucune tâche.
        let mut a = air();
        assert!(a.tell(acts::parachute(Some(0)), 0));
        assert_eq!(a.step(0, true, 250, 10, |_| true), (Order::None, Lead::Aloft));
        assert_eq!(a.pace_max(), Some(AIR_PACE_MAX));
        a.tell(acts::parachute(Some(2)), 3000);
        assert_eq!(a.step(0, true, 250, 3010, |_| true), (Order::None, Lead::Aloft));
        // Fini : seulement quand les poses montrées y arrivent (le retard d'affichage).
        a.tell(acts::parachute(None), 9000);
        assert_eq!(a.step(0, true, 250, 9100, |_| true).1, Lead::Aloft);
        assert_eq!(a.step(0, true, 250, 9250, |_| true), (Order::None, Lead::Ground));
        assert_eq!(a.pace_max(), None);
        // Loin : la chute libre, puis la voile, chacune une fois ; à la fin, ses tâches retirées.
        let mut a = air();
        a.tell(acts::parachute(Some(0)), 0);
        assert_eq!(a.step(0, false, 250, 10, |_| true), (Order::SkyDive, Lead::Task(SKY_SLACK_M)));
        assert_eq!(a.step(0, false, 250, 20, |_| true), (Order::None, Lead::Task(SKY_SLACK_M)));
        a.tell(acts::parachute(Some(1)), 2000);
        assert_eq!(a.step(0, false, 250, 2010, |_| true).0, Order::Parachute);
        a.tell(acts::parachute(Some(2)), 2500);
        assert_eq!(a.step(0, false, 250, 2510, |_| true).0, Order::None, "déjà ouverte");
        a.tell(acts::parachute(Some(3)), 8000);
        assert_eq!(a.step(0, false, 250, 8010, |_| true).0, Order::None);
        a.tell(acts::parachute(None), 9000);
        assert_eq!(a.step(0, false, 250, 9300, |_| true), (Order::Clear, Lead::Ground));
    }

    #[test]
    fn a_parachute_state_said_again_mid_flight_reaches_a_newcomer_without_a_second_task() {
        let mut a = air();
        // Arrivée en cours de vol : l'état redit chaque seconde suffit.
        a.tell(acts::parachute(Some(2)), 0);
        assert_eq!(a.step(0, false, 250, 10, |_| true).0, Order::Parachute);
        a.tell(acts::parachute(Some(2)), 1000);
        assert_eq!(a.step(0, false, 250, 1010, |_| true).0, Order::None);
        // Une chute libre redite après la voile (un ordre ancien) ne la referme pas.
        a.tell(acts::parachute(Some(0)), 1100);
        assert_eq!(a.step(0, false, 250, 1110, |_| true).0, Order::None);
    }

    #[test]
    fn the_teller_says_changes_first_then_repeats_each_second() {
        let mut t = Teller::default();
        assert_eq!(t.tell(false, Some(None), 0), None);
        assert_eq!(t.tell(true, None, 16), Some(acts::LADDER));
        assert!(t.changed());
        assert_eq!(t.tell(true, None, 32), None);
        assert_eq!(t.tell(true, None, 16 + SAY_AGAIN_MS), Some(acts::LADDER));
        assert!(!t.changed(), "une redite");
        assert_eq!(t.tell(false, None, 1100), Some(acts::LADDER_OFF));
        assert_eq!(t.tell(false, Some(Some(0)), 1200), Some(acts::parachute(Some(0))));
        // Pas relu : l'état d'avant tient.
        assert_eq!(t.tell(false, None, 1300), None);
        assert_eq!(t.tell(false, Some(Some(2)), 1400), Some(acts::parachute(Some(2))));
        assert_eq!(t.tell(false, None, 1400 + SAY_AGAIN_MS), Some(acts::parachute(Some(2))));
        assert_eq!(t.tell(false, Some(None), 2500), Some(acts::parachute(None)));
        assert_eq!(t.tell(false, Some(None), 9000), None, "rien à redire au sol");
        // Un geste refusé par la liaison est redit.
        assert_eq!(t.tell(true, None, 9100), Some(acts::LADDER));
        t.retry();
        assert_eq!(t.tell(true, None, 9116), Some(acts::LADDER));
        // Ma place du décor : relue à l'arrêt seulement, dite, redite chaque seconde, puis quittée dès que je bouge.
        let mut t = Teller::default();
        assert!(t.read_post(true, POST_READ_MS) && !t.read_post(true, POST_READ_MS + 16));
        assert_eq!(t.tell_post(Some(true), 300), Some(acts::POSTED));
        assert!(t.post_changed());
        assert_eq!(t.tell_post(None, 400), None);
        assert_eq!(t.tell_post(None, 300 + SAY_AGAIN_MS), Some(acts::POSTED));
        assert!(!t.post_changed(), "une redite");
        assert!(!t.read_post(false, 1400));
        assert_eq!(t.tell_post(None, 1400), Some(acts::POSTED_OFF));
        assert_eq!(t.tell_post(None, 3000), None, "rien à redire debout");
        assert_eq!(t.tell_post(Some(true), 3100), Some(acts::POSTED));
        t.retry_post();
        assert_eq!(t.tell_post(None, 3116), Some(acts::POSTED), "refusé par la liaison : redit");
        // Relu toutes les SKY_READ_MS au sol, à chaque passage en l'air.
        let mut t = Teller::default();
        assert!(t.read_sky(SKY_READ_MS) && !t.read_sky(SKY_READ_MS + 16));
        t.tell(false, Some(Some(0)), SKY_READ_MS + 16);
        assert!(t.read_sky(SKY_READ_MS + 32));
    }
}
