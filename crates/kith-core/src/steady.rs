use std::{
    hash::{DefaultHasher, Hash, Hasher},
    pin::pin,
    sync::Arc,
};

use futures_util::{FutureExt, Stream, StreamExt};
use matrix_sdk::ruma::OwnedUserId;
use matrix_sdk_ui::{
    eyeball_im::VectorDiff,
    timeline::{Timeline, TimelineItem as SdkTimelineItem},
};
use rustc_hash::FxHashSet;
use tokio::{sync::Notify, task::JoinHandle};

use crate::{ListChange, TimelineItem, originals::Originals};

const PAGE_EVENTS: u16 = 50;
const MAX_PAGES: usize = 20;
const ANCHORS: usize = 5;
const ANCHOR_SHARE: usize = 10;
const ANCHOR_BIT: u64 = 1;

type Change = ListChange<TimelineItem>;

pub(crate) async fn forward(
    timeline: &Arc<Timeline>,
    own_user: OwnedUserId,
    stream: impl Stream<Item = Vec<VectorDiff<Arc<SdkTimelineItem>>>>,
    read: &Notify,
    shown: Vec<u64>,
    mut send: impl FnMut(Vec<Change>) -> bool,
) {
    let mut originals = Originals::new(timeline.clone(), own_user).await;
    let mut list = SteadyList::new(shown);
    let mut reload: Option<JoinHandle<()>> = None;
    let mut stream = pin!(stream);
    loop {
        let reloaded = async {
            match &mut reload {
                Some(running) => drop(running.await),
                None => std::future::pending().await,
            }
        };
        let mut changes = tokio::select! {
            diffs = stream.next() => match diffs {
                Some(diffs) => list.update(originals.changes(diffs)),
                None => return,
            },
            () = reloaded => {
                while let Some(Some(diffs)) = stream.next().now_or_never() {
                    list.update(originals.changes(diffs));
                }
                list.finish()
            }
        };
        if list.is_rebuilt() {
            changes = list.finish();
        }
        match (list.rebuilding.is_some(), &reload) {
            (true, None) => reload = Some(tokio::spawn(load_again(timeline.clone()))),
            (false, Some(running)) => {
                running.abort();
                reload = None;
            }
            _ => {}
        }
        if !changes.is_empty() {
            if !send(changes) {
                return;
            }
            read.notify_one();
        }
    }
}

async fn load_again(timeline: Arc<Timeline>) {
    for _ in 0..MAX_PAGES {
        if !matches!(timeline.paginate_backwards(PAGE_EVENTS).await, Ok(false)) {
            return;
        }
    }
}

struct SteadyList {
    shown: Vec<u64>,
    anchors: Vec<u64>,
    rebuilding: Option<Vec<TimelineItem>>,
}

impl SteadyList {
    fn new(shown: Vec<u64>) -> Self {
        Self {
            shown,
            anchors: Vec::new(),
            rebuilding: None,
        }
    }

    fn update(&mut self, changes: Vec<Change>) -> Vec<Change> {
        if let Some(list) = &mut self.rebuilding {
            for change in changes {
                change.apply(list);
            }
            return Vec::new();
        }
        let emptied = changes.iter().rposition(|change| match change {
            ListChange::Clear => true,
            ListChange::Reset(items) => items.is_empty(),
            _ => false,
        });
        let Some(emptied) = emptied.filter(|_| !self.shown.is_empty()) else {
            for change in &changes {
                change.map_ref(key).apply(&mut self.shown);
            }
            return changes;
        };
        self.anchors = self
            .shown
            .iter()
            .copied()
            .filter(|key| key & ANCHOR_BIT != 0)
            .take(ANCHORS.min(self.shown.len() / ANCHOR_SHARE + 1))
            .collect();
        let mut list = Vec::new();
        for change in changes.into_iter().skip(emptied + 1) {
            change.apply(&mut list);
        }
        self.rebuilding = Some(list);
        Vec::new()
    }

    fn is_rebuilt(&self) -> bool {
        self.rebuilding.as_ref().is_some_and(|list| {
            list.iter()
                .take(PAGE_EVENTS.into())
                .any(|item| self.anchors.contains(&key(item)))
        })
    }

    fn finish(&mut self) -> Vec<Change> {
        let Some(list) = self.rebuilding.take() else {
            return Vec::new();
        };
        let keys = keys(&list);
        let changes = difference(&self.shown, &keys, list);
        self.shown = keys;
        changes
    }
}

fn difference<T>(shown: &[u64], keys: &[u64], list: Vec<T>) -> Vec<ListChange<T>> {
    let wanted: FxHashSet<u64> = keys.iter().copied().collect();
    let kept: Vec<u64> = shown
        .iter()
        .copied()
        .filter(|key| wanted.contains(key))
        .collect();
    let known: FxHashSet<u64> = kept.iter().copied().collect();
    let same_order = keys
        .iter()
        .filter(|key| known.contains(key))
        .eq(kept.iter());
    if !same_order {
        return vec![ListChange::Reset(list)];
    }
    let removed = shown
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, key)| !wanted.contains(key))
        .map(|(index, _)| ListChange::Remove { index });
    let placed = list.into_iter().enumerate().map(|(index, value)| {
        if known.contains(&keys[index]) {
            ListChange::Set { index, value }
        } else {
            ListChange::Insert { index, value }
        }
    });
    removed.chain(placed).collect()
}

pub(crate) fn keys(items: &[TimelineItem]) -> Vec<u64> {
    items.iter().map(key).collect()
}

fn key(item: &TimelineItem) -> u64 {
    let mut hasher = DefaultHasher::new();
    std::mem::discriminant(item).hash(&mut hasher);
    match item {
        TimelineItem::DayDivider { timestamp_ms } => timestamp_ms.hash(&mut hasher),
        TimelineItem::Message(message) => message.id.hash(&mut hasher),
        TimelineItem::Notice(notice) => {
            notice.timestamp_ms.hash(&mut hasher);
            notice.sender_id.hash(&mut hasher);
            notice.subject_id.hash(&mut hasher);
        }
        TimelineItem::Hidden => {}
    }
    let hash = hasher.finish() & !ANCHOR_BIT;
    match item {
        TimelineItem::Message(_) | TimelineItem::Notice(_) => hash | ANCHOR_BIT,
        TimelineItem::DayDivider { .. } | TimelineItem::Hidden => hash,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Notice, StateChange};

    fn applied(shown: &[u64], next: &[u64]) -> (Vec<u64>, usize) {
        let changes = difference(shown, next, next.to_vec());
        let resets = changes
            .iter()
            .filter(|change| matches!(change, ListChange::Reset(_)))
            .count();
        let mut list = shown.to_vec();
        for change in changes {
            change.apply(&mut list);
        }
        (list, resets)
    }

    #[test]
    fn a_reloaded_list_changes_only_where_it_differs() {
        for next in [
            vec![1, 3, 5],
            vec![0, 1, 2, 3, 9, 4, 5, 6],
            vec![7, 8],
            vec![],
        ] {
            assert_eq!(applied(&[1, 2, 3, 4, 5], &next), (next, 0));
        }
        assert_eq!(applied(&[1, 2, 3], &[3, 2, 1]), (vec![3, 2, 1], 1));
        assert_eq!(applied(&[1, 1, 2], &[1, 2]), (vec![1, 2], 1));
    }

    #[test]
    fn a_cleared_list_stays_until_its_oldest_item_is_back() {
        let day = TimelineItem::DayDivider { timestamp_ms: 0 };
        let notice = |timestamp_ms| {
            TimelineItem::Notice(Box::new(Notice {
                sender_id: "@a:x".into(),
                sender_name: "a".into(),
                subject_id: "@a:x".into(),
                subject_name: "a".into(),
                timestamp_ms,
                change: StateChange::Joined,
            }))
        };
        let mut list = SteadyList::new(keys(&[day.clone(), notice(1), notice(2), notice(3)]));
        assert!(list.update(vec![ListChange::Clear]).is_empty());
        assert!(
            list.update(vec![ListChange::PushFront(notice(3))])
                .is_empty()
        );
        list.update(vec![ListChange::PushFront(day.clone())]);
        assert!(!list.is_rebuilt());
        list.update(vec![ListChange::Insert {
            index: 1,
            value: notice(1),
        }]);
        assert!(list.is_rebuilt());
        let changes = list.finish();
        assert!(matches!(changes[0], ListChange::Remove { index: 2 }));
        assert_eq!(changes.len(), 4);
        assert_eq!(list.update(vec![ListChange::PopBack]).len(), 1);
    }
}
