//! Seuls les gestes encore en cours accompagnent une arrivée. Un geste ponctuel n'est jamais rejoué.

use super::{ABOARD_REACH_M, CLAIM_REACH_M, RiderDistance, TickTime, View, World, dead, seat_message};
use macca_sync::{ClipPair, EntityMessage, NetId, READS_SCENE, acts};

/// Les clips sont renouvelés toutes les 2 s et le téléphone toutes les 5 s.
const CLIP_MS: u64 = 6500;
const PHONE_MS: u64 = 9000;
const SWEEP_MS: u64 = 250;

/// Les deux états persistent au-delà de leur message. Conserver aussi la date d'un
/// rangement et d'une main vide pour qu'un ancien changement ne les annule pas.
#[derive(Default)]
pub(super) struct CarryClock {
    pub(super) phone: Option<u64>,
    held: Option<u64>,
}

pub(super) fn participants(message: &EntityMessage) -> Option<[NetId; 2]> {
    match *message {
        EntityMessage::Hit { ped, from, .. } | EntityMessage::HitAt { ped, from, .. } => Some([from, ped]),
        EntityMessage::Strike { ped, target, .. } => Some([ped, target]),
        _ => None,
    }
}

#[derive(Default)]
pub(super) struct Active {
    pub(super) phone: Option<(u64, u8)>,
    clips: Option<(u64, ClipPair)>,
}

#[derive(Default)]
pub(super) struct Reset {
    since_ms: u32,
    prune_interactions: bool,
    prune_exchanges: bool,
    phone: bool,
    clips: bool,
}

impl View {
    pub(super) fn current(&self, h: TickTime, time_ms: u32) -> bool {
        Self::since(self.changed_ms, h, time_ms)
    }

    pub(super) fn current_life(&self, h: TickTime, time_ms: u32) -> bool {
        Self::since(self.changed_ms.max(self.life_us.map(|us| us / 1000)), h, time_ms)
    }

    pub(super) fn after_return(&self, h: TickTime, time_ms: u32) -> bool {
        // Une égalité ne distingue pas deux vies dans la même milliseconde.
        Self::since(self.changed_ms.max(self.life_us.map(|us| us / 1000 + 1)), h, time_ms)
    }

    fn since(start: Option<u64>, h: TickTime, time_ms: u32) -> bool {
        let now = h.us / 1000;
        start.is_none_or(|start| {
            let delta = time_ms.wrapping_sub(now as u32) as i32;
            now.saturating_add_signed(i64::from(delta)) >= start
        })
    }
}

/// La nouvelle liaison connaît l'heure de capture. Une ancienne reçoit la phase actuelle
/// de la première animation encore active, avec la principale en priorité.
fn message(ped: NetId, reads: u8, at: u64, clips: ClipPair, now: u64) -> EntityMessage {
    let age = now.saturating_sub(at);
    if reads < READS_SCENE {
        return EntityMessage::Clip { ped, clip: clips.advanced(age).first() };
    }
    let ongoing = clips.0.map(|c| if c.phase_at(age).is_some() { c } else { macca_sync::Clip::NONE });
    EntityMessage::Clips { ped, time_ms: at as u32, clips: ClipPair(ongoing) }
}

impl Active {
    pub(super) fn replay(&self, player: u32, reads: u8, ped: NetId, now: u64, out: &mut Vec<(u32, EntityMessage)>) {
        if let Some((_, act)) = self.phone.filter(|(at, _)| now < at + PHONE_MS) {
            out.push((player, EntityMessage::Act { ped, act }));
        }
        if let Some((at, clips)) = self.clips.filter(|(at, _)| now < at + CLIP_MS)
            && clips.advanced(now.saturating_sub(at)) != ClipPair::NONE
        {
            out.push((player, message(ped, reads, at, clips, now)));
        }
    }
}

impl World {
    pub(super) fn accept_carry(&mut self, player: u32, epoch: u32, time_ms: u32, phone: bool, h: TickTime) -> bool {
        let Some(view) = self.players.get_mut(&player) else { return false };
        let Some(record) = super::alive(&self.records, view.ped) else { return false };
        if record.epoch != epoch || !view.current_life(h, time_ms) {
            return false;
        }
        let now = h.us / 1000;
        let delta = time_ms.wrapping_sub(now as u32) as i32;
        let Some(at) = now.checked_add_signed(i64::from(delta)) else { return false };
        // Une main vide doit finir par arriver même après une longue coupure du canal
        // fiable. Seul le mode, renouvelé par son émetteur, possède une durée de vie.
        if at.saturating_sub(now) * 1000 > self.r.future_max_us || (phone && now.saturating_sub(at) >= PHONE_MS) {
            return false;
        }
        let last = if phone { &mut view.carry.phone } else { &mut view.carry.held };
        if last.is_some_and(|previous| previous > at) {
            return false;
        }
        *last = Some(at);
        true
    }

    /// Garder la prise précise pour les arrivées. Pour les anciens lecteurs, une variation
    /// de prise ne change rien si la liste entière, une fois traduite, reste identique.
    pub(super) fn show_held(&mut self, ped: NetId, held: macca_sync::Held, stamp: Option<(u32, u32)>, out: &mut Vec<(u32, EntityMessage)>) {
        let previous = self.shown.get(&ped).and_then(|list| list.iter().find_map(|m| match m {
            EntityMessage::Held { held, .. } => Some(*held),
            _ => None,
        }));
        let plain = EntityMessage::Held { ped, held };
        if !self.remember(ped, plain) {
            return;
        }
        let min_reads = if previous.is_some_and(|old| old.for_reader(0) == held.for_reader(0)) {
            macca_sync::READS_SCENE
        } else {
            0
        };
        let timed = stamp.map(|(epoch, time_ms)| EntityMessage::HeldAt { ped, held, epoch, time_ms });
        self.tell_carry(ped, plain, timed, min_reads, out);
    }

    pub(super) fn tell_carry(&self, ped: NetId, plain: EntityMessage, timed: Option<EntityMessage>, min_reads: u8, out: &mut Vec<(u32, EntityMessage)>) {
        let timed = timed.unwrap_or(plain);
        let Some(owner) = super::live_mirror(&self.mirrors, ped) else { return };
        for (&player, view) in &self.players {
            if view.reads >= min_reads && player != owner.owner && view.instance == owner.instance && view.sees(ped) {
                let message = if view.reads >= macca_sync::READS_SCENE { timed } else { plain };
                out.push((player, Self::carry_for(message, view.reads)));
            }
        }
    }

    pub(super) fn set_clips(&mut self, player: u32, time_ms: u32, clips: ClipPair, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(view) = self.players.get(&player) else { return };
        if !clips.is_valid() || !view.current_life(h, time_ms) {
            return;
        }
        let (ped, instance) = (view.ped, view.instance);
        self.show_clips(player, ped, instance, time_ms, clips, h, out);
    }

    /// De même, pour un personnage de script qu'il simule.
    pub(super) fn set_npc_clips(&mut self, ped: NetId, time_ms: u32, clips: ClipPair, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let known = super::alive(&self.records, ped).filter(|_| self.scripts.contains_key(&ped)).map(|f| (f.owner, f.instance));
        if let Some((owner, instance)) = known.filter(|_| clips.is_valid()) {
            self.show_clips(owner, ped, instance, time_ms, clips, h, out);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn show_clips(&mut self, player: u32, ped: NetId, instance: u32, time_ms: u32, clips: ClipPair, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let now = h.us / 1000;
        let delta = time_ms.wrapping_sub(now as u32) as i32;
        if delta > 250 || delta <= -(CLIP_MS as i32) {
            return;
        }
        let at = now.saturating_add_signed(i64::from(delta));
        let state = self.actions.entry(ped).or_default();
        // Conserver aussi la date de l'arrêt pendant toute la fenêtre de réception.
        // À date égale, le dernier message fiable reste déterminant.
        if state.clips.is_some_and(|(previous, _)| at < previous) {
            return;
        }
        state.clips = Some((at, clips));
        let old = message(ped, 0, at, clips, now);
        let new = message(ped, READS_SCENE, at, clips, now);
        for (&p, v) in &self.players {
            if p != player && v.instance == instance && v.sees(ped) {
                out.push((p, if v.reads < READS_SCENE { old } else { new }));
            }
        }
    }

    /// Le corps et les clips peuvent arriver avant la pose qui date la transition.
    pub(super) fn change_life(&mut self, player: u32, ped: NetId, at_us: u64, h: TickTime) {
        let Some(view) = self.players.get_mut(&player).filter(|v| v.ped == ped) else { return };
        view.life_us = Some(at_us);
        view.carry = CarryClock::default();
        self.return_checks.remove(&ped);
        let at = at_us / 1000;
        let reset = self.life_resets.entry(ped).or_default();
        reset.since_ms = at as u32;
        reset.prune_interactions = true;
        reset.prune_exchanges = true;
        self.claims.retain(|c| c.player != player);
        let mirror = &mut self.mirrors[ped.index as usize];
        if mirror.with_body && !view.current_life(h, mirror.body_ms) {
            mirror.with_body = false;
            self.bodies.remove(&ped);
        }
        if let Some(state) = self.actions.get_mut(&ped) {
            reset.phone |= state.phone.take().is_some();
            if let Some((start, clips)) = state.clips && start < at {
                state.clips = None;
                reset.clips |= clips != ClipPair::NONE;
            }
        }
    }

    /// Une réplique ou une entrée en véhicule ne porte pas de date. À la première nouvelle
    /// intention après le retour, écarter celles déjà en file et garder la nouvelle.
    pub(super) fn can_interact(&mut self, ped: NetId, out: &mut Vec<(u32, EntityMessage)>) -> bool {
        if dead(self.record(ped).and_then(|f| f.pose.as_ref())) {
            return false;
        }
        if let Some(reset) = self.life_resets.get_mut(&ped) && std::mem::take(&mut reset.prune_interactions) {
            out.retain(|(_, m)| !matches!(m, EntityMessage::Speech { ped: id, .. } | EntityMessage::Board { ped: id, .. } if *id == ped));
        }
        true
    }

    /// Les deux participants comptent. Un geste sans cible connue reste une animation du joueur.
    pub(super) fn can_exchange(&mut self, from: NetId, target: NetId, out: &mut Vec<(u32, EntityMessage)>) -> bool {
        let Some(source) = self.record(from) else { return false };
        if dead(source.pose.as_ref()) || (!target.is_none() && self.record(target)
            .is_none_or(|t| t.instance != source.instance || dead(t.pose.as_ref()))) {
            return false;
        }
        for ped in [from, target] {
            if let Some(reset) = self.life_resets.get_mut(&ped) && std::mem::take(&mut reset.prune_exchanges) {
                out.retain(|(_, m)| !participants(m).is_some_and(|pair| pair.contains(&ped)));
            }
        }
        true
    }

    /// Une annonce peut aussi suivre la pose de retour. Un doublon ne prolonge pas le délai.
    pub(super) fn watch_late_link(&mut self, player: u32, h: TickTime) {
        let Some(view) = self.players.get(&player) else { return };
        let Some(start) = view.life_us else { return };
        let until = start.saturating_add(self.r.age_max_us);
        if h.us <= until {
            self.return_checks.entry(view.ped).or_insert(until);
        }
    }

    /// Si le décalage des deux captures suffit à expliquer l'écart, reprendre la comparaison
    /// aux battements suivants. Une preuve de proximité ou de séparation clôt le contrôle.
    fn check_return(&mut self, ped: NetId, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) -> bool {
        let Some(actor) = self.record(ped).filter(|f| !dead(f.pose.as_ref())) else { return false };
        let player = actor.owner;
        let seat = self.players.get(&player).and_then(|view| view.seat);
        let seated = seat.map(|(car, _)| self.rider_distance(ped, car, CLAIM_REACH_M));
        if let Some((car, place)) = seat && seated == Some(RiderDistance::Far) {
            out.retain(|(_, m)| !matches!(m, EntityMessage::Seat { ped: id, vehicle, .. } if *id == ped && *vehicle == car));
            if let Some(view) = self.players.get_mut(&player) {
                view.seat = None;
                view.passenger_epoch = 0;
                view.before_driving = None;
            }
            self.seats_changed = true;
            if place == -1 && self.record(car).is_some_and(|f| f.owner == player) {
                self.set_owner(car, 0, h);
                self.last_drivers.remove(&car);
            }
            self.show(ped, seat_message(ped, None), out);
        }
        let standing = self.shown.get(&ped).into_iter().flatten().find_map(|m| match m {
            EntityMessage::Aboard { vehicle, .. } => Some(*vehicle),
            _ => None,
        });
        let aboard = standing.map(|car| self.rider_distance(ped, car, ABOARD_REACH_M));
        if aboard == Some(RiderDistance::Far) {
            out.retain(|(_, m)| !matches!(m, EntityMessage::Aboard { ped: id, .. } if *id == ped));
            self.show(ped, EntityMessage::Aboard { ped, vehicle: NetId::NONE }, out);
        }
        seated == Some(RiderDistance::Uncertain) || aboard == Some(RiderDistance::Uncertain)
    }

    /// Une reprise peut avoir préparé l'ancien geste au début du battement. Ne garder qu'un seul
    /// état pour ce canal, y compris si un nouveau geste valide a déjà remplacé le précédent.
    fn finish_life_changes(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if self.life_resets.is_empty() {
            return;
        }
        let now = h.us / 1000;
        out.retain(|(_, m)| {
            if let Some(pair) = participants(m) {
                return !pair.iter().any(|p| self.life_resets.get(p).is_some_and(|r| r.prune_exchanges));
            }
            let (ped, phone) = match m {
                EntityMessage::PhoneAt { ped, .. } => (ped, true),
                EntityMessage::Act { ped, act } if acts::phone_mode(*act).is_some() => (ped, true),
                EntityMessage::Clip { ped, .. } | EntityMessage::Clips { ped, .. } => (ped, false),
                EntityMessage::Hands { ped, hands } => return self.life_resets.get(ped)
                    .is_none_or(|r| hands.time_ms.wrapping_sub(r.since_ms) as i32 >= 0),
                EntityMessage::Board { ped, .. } | EntityMessage::Speech { ped, .. } =>
                    return !self.life_resets.get(ped).is_some_and(|r| r.prune_interactions),
                _ => return true,
            };
            let Some(reset) = self.life_resets.get_mut(ped) else { return true };
            // Même si une animation fraîche a déjà remplacé l'ancienne dans le cache.
            reset.phone |= phone;
            reset.clips |= !phone;
            false
        });
        let mut changes = std::mem::take(&mut self.life_resets);
        for (ped, reset) in changes.drain() {
            self.return_checks.insert(ped, h.us.saturating_add(self.r.age_max_us));
            if !reset.phone && !reset.clips {
                continue;
            }
            let Some(actor) = super::live_mirror(&self.mirrors, ped) else { continue };
            let state = self.actions.get(&ped);
            for (&player, v) in &self.players {
                if player == actor.owner || v.refresh_peds || v.instance != actor.instance || !v.sees(ped) {
                    continue;
                }
                if reset.phone {
                    let act = state.and_then(|a| a.phone).map_or(acts::phone(None), |(_, act)| act);
                    out.push((player, EntityMessage::Act { ped, act }));
                }
                if reset.clips {
                    let (at, clips) = state.and_then(|a| a.clips).unwrap_or((now, ClipPair::NONE));
                    out.push((player, message(ped, v.reads, at, clips, now)));
                }
            }
        }
        self.life_resets = changes;
    }

    pub(super) fn expire_actions(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        self.finish_life_changes(h, out);
        if !self.return_checks.is_empty() {
            let mut pending = std::mem::take(&mut self.return_checks);
            pending.retain(|&ped, until| h.us <= *until && self.check_return(ped, h, out));
            self.return_checks = pending;
        }
        let now = h.us / 1000;
        if now < self.next_expiry_ms {
            return;
        }
        self.next_expiry_ms = now + SWEEP_MS;
        self.actions.retain(|&ped, state| {
            let phone = state.phone.is_some_and(|(at, _)| now >= at + PHONE_MS);
            let clips = state.clips.take_if(|(at, _)| now >= *at + CLIP_MS)
                .is_some_and(|(_, prior)| prior != ClipPair::NONE);
            if phone || clips {
                let Some(m) = super::live_mirror(&self.mirrors, ped) else { return false };
                for (&p, v) in &self.players {
                    if v.instance == m.instance && v.sees(ped) {
                        if phone {
                            out.push((p, EntityMessage::Act { ped, act: acts::phone(None) }));
                        }
                        if clips {
                            out.push((p, message(ped, v.reads, now, ClipPair::NONE, now)));
                        }
                    }
                }
                if phone { state.phone = None; }
            }
            state.phone.is_some() || state.clips.is_some()
        });
    }
}
