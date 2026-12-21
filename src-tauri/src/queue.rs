use crate::models::PlayMode;
use rand::seq::SliceRandom;
use std::collections::HashSet;

#[derive(Default)]
pub struct Queue {
    visible: Vec<String>,
    // Traversed rounds stay intact so going forward after Prev never re-rolls.
    shuffled: Vec<String>,
    cursor: Option<usize>,
    pub mode: PlayMode,
    failed: HashSet<String>,
}

impl Queue {
    // Translate every occurrence, including history from earlier shuffle rounds.
    pub fn remap(&mut self, paths: &std::collections::HashMap<&str, &str>) {
        for id in self.visible.iter_mut().chain(&mut self.shuffled) {
            if let Some(new) = paths.get(id.as_str()) {
                *id = (*new).to_owned();
            }
        }
    }

    fn order(&self) -> &[String] {
        if self.mode == PlayMode::Shuffle {
            &self.shuffled
        } else {
            &self.visible
        }
    }

    pub fn current(&self) -> Option<&str> {
        self.cursor.map(|i| self.order()[i].as_str())
    }

    pub fn replace(&mut self, ids: Vec<String>, same_directory: bool) -> bool {
        let current = self.current().map(str::to_owned);
        let previous = std::mem::replace(&mut self.visible, ids);
        self.failed.clear();
        let anchor = current
            .as_ref()
            .filter(|id| same_directory && self.visible.contains(id));
        let Some(id) = anchor else {
            self.cursor = None;
            self.shuffled.clear();
            return false;
        };
        if self.mode == PlayMode::Shuffle {
            let valid: HashSet<_> = self.visible.iter().collect();
            let old: HashSet<_> = previous.iter().collect();
            let pos = self.cursor.unwrap();
            let new_pos = self.shuffled[..pos]
                .iter()
                .filter(|s| valid.contains(s))
                .count();
            self.shuffled.retain(|s| valid.contains(s));
            self.cursor = Some(new_pos);
            let mut added: Vec<_> = self
                .visible
                .iter()
                .filter(|s| !old.contains(s))
                .cloned()
                .collect();
            added.shuffle(&mut rand::rng());
            self.shuffled.extend(added);
        } else {
            self.cursor = self.visible.iter().position(|s| s == id);
        }
        true
    }

    pub fn select(&mut self, id: &str) -> bool {
        let Some(index) = self.visible.iter().position(|s| s == id) else {
            return false;
        };
        self.failed.clear();
        self.cursor = Some(if self.mode == PlayMode::Shuffle {
            self.shuffled = self.visible.clone();
            self.shuffled.swap(0, index);
            self.shuffled[1..].shuffle(&mut rand::rng());
            0
        } else {
            index
        });
        true
    }

    pub fn set_mode(&mut self, mode: PlayMode) {
        if self.mode == mode {
            return;
        }
        let id = self.current().map(str::to_owned);
        self.mode = mode;
        self.shuffled.clear();
        if let Some(id) = id {
            self.select(&id);
        }
    }

    pub fn can_prev(&self) -> bool {
        self.cursor.is_some_and(|i| {
            i > 0 || matches!(self.mode, PlayMode::ListLoop | PlayMode::SingleLoop)
        })
    }

    pub fn can_next(&self) -> bool {
        !self.visible.is_empty()
            && (self.mode != PlayMode::Sequential
                || self.cursor.is_none_or(|i| i + 1 < self.visible.len()))
    }

    pub fn prev(&mut self) -> bool {
        if !self.can_prev() {
            return false;
        }
        self.failed.clear();
        self.cursor = Some(
            self.cursor
                .unwrap()
                .checked_sub(1)
                .unwrap_or(self.visible.len() - 1),
        );
        true
    }

    pub fn next(&mut self, natural: bool) -> bool {
        self.failed.clear();
        if natural && self.mode == PlayMode::SingleLoop && self.cursor.is_some() {
            return true;
        }
        self.advance()
    }

    fn advance(&mut self) -> bool {
        if !self.can_next() {
            return false;
        }
        let index = self.cursor.map_or(0, |i| i + 1);
        if self.mode == PlayMode::Shuffle && index == self.shuffled.len() {
            let mut round = self.visible.clone();
            round.shuffle(&mut rand::rng());
            if round.len() > 1 && round.first() == self.shuffled.last() {
                round.swap(0, 1);
            }
            self.shuffled.extend(round);
        }
        self.cursor = Some(index % self.order().len());
        true
    }

    pub fn started(&mut self) {
        self.failed.clear();
    }

    // Errors bypass single-repeat and never retry the same broken track in one pass.
    pub fn skip_failed(&mut self) -> bool {
        let Some(id) = self.current().map(str::to_owned) else {
            return false;
        };
        self.failed.insert(id);
        if self.failed.len() >= self.visible.len() {
            return false;
        }
        while self.advance() {
            if !self.failed.contains(self.current().unwrap()) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use PlayMode::*;

    fn list(ids: &str) -> Vec<String> {
        ids.chars().map(|c| c.to_string()).collect()
    }

    fn queue(mode: PlayMode) -> Queue {
        let mut q = Queue::default();
        q.replace(list("abc"), false);
        q.set_mode(mode);
        assert!(q.select("a"));
        q
    }

    #[test]
    fn sequential_stops_at_edges() {
        let mut q = queue(Sequential);
        assert!(!q.prev());
        assert!(q.next(true));
        assert!(q.next(false));
        assert!(!q.next(true));
        assert!(!q.next(false));
        assert_eq!(q.current(), Some("c"));
    }

    #[test]
    fn loop_modes_distinguish_manual_switches() {
        for mode in [ListLoop, SingleLoop] {
            let mut q = queue(mode);
            assert!(q.prev());
            assert_eq!(q.current(), Some("c"));
            assert!(q.next(true));
            assert_eq!(q.current(), Some(if mode == ListLoop { "a" } else { "c" }));
            q.select("c");
            assert!(q.next(false));
            assert_eq!(q.current(), Some("a"));
        }
    }

    #[test]
    fn shuffle_preserves_rounds_and_reanchors() {
        let mut q = queue(Sequential);
        q.select("b");
        q.set_mode(Shuffle);
        assert_eq!(q.current(), Some("b"));
        for _ in 0..15 {
            assert!(q.next(true));
        }
        for round in q.shuffled.chunks(3) {
            assert_eq!(round.iter().collect::<HashSet<_>>().len(), 3);
        }
        assert!(q.shuffled.windows(2).all(|pair| pair[0] != pair[1]));
        let path = q.shuffled.clone();
        for _ in 0..15 {
            assert!(q.prev());
        }
        for id in &path[1..16] {
            assert!(q.next(false));
            assert_eq!(q.current(), Some(id.as_str()));
        }
        assert_eq!(path, q.shuffled);
        q.select("c");
        assert_eq!(q.shuffled.len(), 3);
        assert_eq!(q.current(), Some("c"));
        q.set_mode(Sequential);
        assert!(!q.can_next());
        assert_eq!(q.current(), Some("c"));
    }

    #[test]
    fn refresh_preserves_history_and_filters_deleted_tracks() {
        let mut q = queue(Shuffle);
        q.next(false);
        let before = q.shuffled[..2].to_vec();
        let new_ids = vec![before[1].clone(), before[0].clone(), "d".into()];
        assert!(q.replace(new_ids.clone(), true));
        assert_eq!(q.shuffled[..2], before);
        assert_eq!(q.current(), Some(before[1].as_str()));
        assert_eq!(q.shuffled[2], "d");
        q.set_mode(Sequential);
        assert!(q.replace(list("abcd"), true));
        assert_eq!(q.current(), Some(before[1].as_str()));
        assert!(!q.replace(list("d"), true));
        assert_eq!(q.current(), None);
        q.select("d");
        assert!(!q.replace(list("d"), false));
        assert_eq!(q.current(), None);
    }

    #[test]
    fn bad_tracks_terminate_even_in_repeat_modes() {
        for mode in [Sequential, ListLoop, SingleLoop, Shuffle] {
            let mut q = queue(mode);
            let mut attempts = HashSet::new();
            loop {
                assert!(attempts.insert(q.current().unwrap().to_owned()));
                if !q.skip_failed() {
                    break;
                }
            }
            assert_eq!(attempts.len(), 3);
        }
    }

    #[test]
    fn empty_and_single_item_shuffle_are_safe() {
        let mut q = Queue::default();
        q.set_mode(Shuffle);
        assert!(!q.next(false));
        q.replace(list("a"), false);
        assert!(q.next(false));
        assert!(q.next(true));
        assert!(q.prev());
        assert!(!q.skip_failed());
    }
}
