//! Le geste et les objets suivent la même date d'affichage que les mains.
//! Les instantanés sans date remplacent seulement leur propre canal.

use super::{NetId, Puppet, State, VecDeque};
use macca_sync::Held;

// Jusqu'à dix-sept lectures espacées de 30 ms sur les 500 ms de retard possibles.
// À la reconnexion, privilégier le dernier état d'une rafale plus longue.
const LIMIT: usize = 17;

#[derive(Default)]
struct Changes<T> {
    queue: VecDeque<(u32, T)>,
    last: Option<u32>,
}

impl<T> Changes<T> {
    fn push(&mut self, at: u32, value: T) {
        if self.last.is_some_and(|last| (at.wrapping_sub(last) as i32) < 0) {
            return;
        }
        self.last = Some(at);
        if self.queue.back().is_some_and(|p| p.0 == at) {
            self.queue.pop_back();
        }
        if self.queue.len() >= LIMIT {
            self.queue.pop_front();
        }
        self.queue.push_back((at, value));
    }

    fn due(&mut self, shown: u32) -> Option<T> {
        self.due_at(shown).map(|(_, value)| value)
    }

    fn due_at(&mut self, shown: u32) -> Option<(u32, T)> {
        let mut last = None;
        while self.queue.front().is_some_and(|p| shown.wrapping_sub(p.0) as i32 >= 0) {
            last = self.queue.pop_front();
        }
        last
    }

    fn since(&mut self, at: u32) {
        self.queue.retain(|p| p.0.wrapping_sub(at) as i32 >= 0);
        self.last = Some(self.queue.back().map_or(at, |p| p.0));
    }
}

#[derive(Default)]
pub(in crate::puppets) struct Carry {
    current: Held,
    snapshot_pending: bool,
    epoch: Option<u32>,
    held: Changes<Held>,
    phone: Changes<u8>,
    prepared: Option<u32>,
}

impl State {
    pub(super) fn carry_source(&self, ped: NetId, epoch: u32) -> bool {
        epoch != 0 && self.remotes.values().find(|r| r.netid == ped).is_some_and(|r| {
            r.last.map(|p| p.0).or_else(|| r.first.map(|p| p.header.epoch)) == Some(epoch)
        })
    }
}

impl Carry {
    fn change_epoch(&mut self, epoch: u32) {
        if self.epoch.is_some_and(|old| old != epoch) {
            *self = Self::default();
        }
        self.epoch = Some(epoch);
    }

    pub(super) fn snapshot(&mut self, held: Held) {
        self.held = Changes::default();
        self.current = held;
        self.snapshot_pending = true;
        self.prepared = None;
    }

    pub(super) fn clear_phone(&mut self) {
        self.phone = Changes::default();
    }

    pub(in crate::puppets) fn items(&mut self, epoch: u32, time_ms: u32, held: Held) {
        self.change_epoch(epoch);
        if self.prepared == Some(time_ms) {
            self.prepared = None;
        }
        self.held.push(time_ms, held);
    }

    pub(in crate::puppets) fn phone(&mut self, epoch: u32, time_ms: u32, act: u8) {
        self.change_epoch(epoch);
        self.phone.push(time_ms, act);
    }

    pub(in crate::puppets) fn present(&mut self, puppet: &mut Puppet, epoch: Option<u32>, shown: u32, returned: Option<u32>) {
        if let Some(epoch) = epoch {
            self.change_epoch(epoch);
        }
        let mut announced = std::mem::take(&mut self.snapshot_pending);
        let mut date = None;
        if let Some(at) = returned {
            // Le geste appartient à une vie. Les effets personnels, eux, figurent
            // toujours dans la fiche serveur. Tenir compte du dernier rangement
            // même si on saute directement de l'ancienne vie à la suivante.
            if self.phone.last.is_some() {
                puppet.act(macca_sync::acts::phone(None));
            }
            if let Some((when, held)) = self.held.due_at(at.wrapping_sub(1)) {
                self.current = held;
                announced = true;
                date = Some(when);
            }
            self.phone.since(at);
            self.held.since(at);
            self.prepared = None;
        }
        if let Some((when, held)) = self.held.due_at(shown) {
            self.current = held;
            announced = true;
            date = Some(when);
            self.prepared = None;
        }
        // Un lâcher et une reprise peuvent tomber entre deux images. Seule une
        // annonce effectivement échue permet de redemander un objet cédé au décor.
        puppet.present_held(self.current, announced, date);
        if let Some(&(at, next)) = self.held.queue.front() && self.prepared != Some(at) {
            puppet.prepare_held(next);
            self.prepared = Some(at);
        }
        if let Some(act) = self.phone.due(shown) {
            puppet.act(act);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macca_sync::{HeldItem, acts};

    fn item(model: u64) -> Held {
        Held::from_slice(&[HeldItem { model, ..Default::default() }])
    }

    #[test]
    fn independent_changes_are_applied_at_the_first_matching_frame() {
        let mut c = Carry::default();
        let mut p = Puppet::new(1);
        let object = item(7);
        c.phone(1, 900, acts::phone(Some(9)));
        c.items(1, 1000, object);
        c.items(1, 1400, Held::default());
        c.phone(1, 1420, acts::phone(None));
        for (shown, occupied, active) in [
            (899, false, false), (900, false, true), (999, false, true),
            (1000, true, true), (1399, true, true), (1400, false, true), (1420, false, false),
        ] {
            c.present(&mut p, Some(1), shown, None);
            assert_eq!(c.current, if occupied { object } else { Held::default() });
            assert_eq!(p.pending_actions().0, active);
        }
    }

    #[test]
    fn legacy_snapshots_and_expiry_cancel_only_the_replaced_state() {
        let mut c = Carry::default();
        let mut p = Puppet::new(1);
        c.items(2, 1100, item(1));
        c.phone(2, 1150, acts::phone(Some(0)));
        c.snapshot(item(2));
        c.present(&mut p, Some(2), 1150, None);
        assert_eq!(c.current, item(2));
        assert!(p.pending_actions().0);
        c.phone(2, 1300, acts::phone(Some(0)));
        c.items(2, 1260, Held::default());
        c.clear_phone();
        p.act(acts::phone(None));
        c.present(&mut p, Some(2), 1310, None);
        assert_eq!(c.current, Held::default());
        assert!(!p.pending_actions().0);
    }

    #[test]
    fn catchup_skips_intermediate_changes_and_wraps_without_reopening() {
        let mut c = Carry::default();
        let mut p = Puppet::new(1);
        c.items(3, u32::MAX - 50, item(1));
        c.phone(3, u32::MAX - 10, acts::phone(Some(0)));
        c.items(3, 15, Held::default());
        c.phone(3, 20, acts::phone(None));
        c.items(3, 16, item(2));
        c.items(3, 16, item(3));
        c.present(&mut p, Some(3), 25, None);
        assert_eq!(c.current, item(3));
        assert!(!p.pending_actions().0);
        c.items(3, 15, item(4));
        c.phone(3, u32::MAX, acts::phone(Some(9)));
        c.present(&mut p, Some(3), 30, None);
        assert_eq!(c.current, item(3));
        assert!(!p.pending_actions().0);
    }

    #[test]
    fn a_return_keeps_personal_equipment_but_skips_the_old_gesture() {
        let mut c = Carry::default();
        let mut p = Puppet::new(1);
        c.items(1, 101, item(1));
        c.phone(1, 104, acts::phone(Some(9)));
        c.items(1, 125, item(2));
        c.phone(1, 128, acts::phone(Some(1)));
        c.present(&mut p, Some(1), 120, Some(110));
        assert_eq!(c.current, item(1));
        assert!(!p.pending_actions().0);
        c.present(&mut p, Some(1), 128, None);
        assert_eq!(c.current, item(2));
        assert!(p.pending_actions().0);
        c.items(1, 139, item(3));
        c.present(&mut p, Some(2), 140, None);
        assert_eq!(c.current, Held::default());
    }

    #[test]
    fn a_return_after_a_skipped_removal_cannot_leave_the_object_in_the_hand() {
        let mut c = Carry::default();
        let mut p = Puppet::new(1);
        c.snapshot(item(1));
        c.phone(1, 900, acts::phone(Some(0)));
        c.present(&mut p, Some(1), 980, None);
        assert!(p.pending_actions().0);
        c.items(1, 990, Held::default());
        c.present(&mut p, Some(1), 1040, Some(1020));
        assert_eq!(c.current, Held::default());
        assert!(!p.pending_actions().0);
        c.items(1, 991, item(2));
        c.present(&mut p, Some(1), 1050, None);
        assert_eq!(c.current, Held::default());
    }

    #[test]
    fn the_queue_is_bounded_and_keeps_the_final_release() {
        let mut line = Changes::default();
        for at in 1..1000 { line.push(at, at); }
        line.push(1000, 0);
        assert_eq!(line.queue.len(), LIMIT);
        assert_eq!(line.due(999), Some(999));
        assert_eq!(line.due(1001), Some(0));
        assert_eq!(line.due(1002), None);
    }
}
