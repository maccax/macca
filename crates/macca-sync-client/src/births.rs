//! L'ordre dans lequel les autres apparaissent : quels modèles le jeu charge d'abord, puis qui naît. Tout demandé d'un coup, le
//! jeu chargeait 40 modèles sans ordre, et la voiture d'un joueur naissait après 39 voitures garées, au bout de 14 s.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Birth {
    Vehicle(u16),
    Ped(u16),
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Rank {
    /// Sans elle, ses occupants ne sont nulle part.
    PlayersCar,
    Player,
    Other,
}

/// Ce qui lui manque pour naître : son modèle (à demander, ou demandé), ou seulement son tour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    ToAsk(u32),
    Loading(u32),
    Ready,
}

#[derive(Clone, Copy, Debug)]
pub struct Waiting {
    pub who: Birth,
    pub rank: Rank,
    pub at: [f32; 3],
    pub stage: Stage,
}

/// Les modèles des autres que le jeu charge en même temps : celui d'un joueur qui arrive passe ainsi devant ceux qui attendent. Ceux des joueurs ne comptent pas.
const MODELS_AT_ONCE: usize = 8;

/// Les modèles à demander maintenant, et celui dont c'est le tour de naître : ce qui touche un joueur d'abord, puis le plus proche de moi.
pub fn choose(me: [f32; 3], mut waiting: Vec<Waiting>) -> (Vec<u32>, Option<Birth>) {
    let far = |w: &Waiting| (0..3).map(|i| (w.at[i] - me[i]).powi(2)).sum::<f32>();
    waiting.sort_unstable_by(|a, b| a.rank.cmp(&b.rank).then(far(a).total_cmp(&far(b))));
    let mut loading: Vec<u32> = Vec::new();
    for w in &waiting {
        if let Stage::Loading(m) = w.stage && !loading.contains(&m) {
            loading.push(m);
        }
    }
    let mut ask = Vec::new();
    for w in &waiting {
        if let Stage::ToAsk(m) = w.stage && !loading.contains(&m) && (w.rank != Rank::Other || loading.len() < MODELS_AT_ONCE) {
            loading.push(m);
            ask.push(m);
        }
    }
    (ask, waiting.iter().find(|w| w.stage == Stage::Ready).map(|w| w.who))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(who: Birth, rank: Rank, x: f32, stage: Stage) -> Waiting {
        Waiting { who, rank, at: [x, 0.0, 0.0], stage }
    }

    #[test]
    fn players_are_born_first_then_the_nearest() {
        let me = [10.0, 0.0, 0.0];
        let parked = w(Birth::Vehicle(1), Rank::Other, 12.0, Stage::Ready);
        let walker = w(Birth::Ped(1), Rank::Other, 50.0, Stage::Ready);
        let player = w(Birth::Ped(2), Rank::Player, 70.0, Stage::Ready);
        let far_car = w(Birth::Vehicle(3), Rank::PlayersCar, 210.0, Stage::Ready);
        let near_car = w(Birth::Vehicle(4), Rank::PlayersCar, 90.0, Stage::Ready);
        let mut waiting = vec![walker, parked, far_car, player, near_car];
        let mut born = Vec::new();
        while let (_, Some(next)) = choose(me, waiting.clone()) {
            waiting.retain(|w| w.who != next);
            born.push(next);
        }
        assert_eq!(born, [near_car.who, far_car.who, player.who, parked.who, walker.who]);
    }

    #[test]
    fn a_player_never_waits_behind_the_models_of_others() {
        let me = [0.0; 3];
        let mut waiting: Vec<Waiting> = (1..=20u16).rev().map(|i| w(Birth::Vehicle(i), Rank::Other, f32::from(i), Stage::ToAsk(u32::from(i)))).collect();
        let (ask, next) = choose(me, waiting.clone());
        assert_eq!((ask, next), ((1..=8).collect(), None), "les huit plus proches");
        waiting.iter_mut().filter(|w| w.at[0] <= 8.0).for_each(|w| w.stage = Stage::Loading(w.at[0] as u32));
        assert_eq!(choose(me, waiting.clone()), (vec![], None));
        waiting.push(w(Birth::Vehicle(99), Rank::PlayersCar, 150.0, Stage::ToAsk(99)));
        assert_eq!(choose(me, waiting.clone()).0, [99], "la place est pleine, il passe quand même");
        // Un modèle chargé libère une place, et un modèle partagé n'en prend qu'une.
        waiting.iter_mut().filter(|w| w.at[0] == 1.0).for_each(|w| w.stage = Stage::Ready);
        waiting.iter_mut().filter(|w| w.at[0] == 2.0).for_each(|w| w.stage = Stage::Loading(3));
        waiting.retain(|w| w.rank == Rank::Other);
        assert_eq!(choose(me, waiting), (vec![9, 10], Some(Birth::Vehicle(1))));
    }
}
