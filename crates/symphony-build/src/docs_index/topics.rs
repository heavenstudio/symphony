//! Group normalized document embeddings independently of their folders. Each document keeps a
//! short list of semantic neighbours. Two groups join only when their average cross-group cosine
//! supports the merge. The member nearest the resulting centroid supplies a real page title.

use super::{IndexedDocument, Similar, Topic};
use std::cmp::Ordering;

const NEIGHBORS: usize = 12;
const RELATED: usize = 3;
const TOPIC_COSINE: f32 = 0.74;
const RELATED_COSINE: f32 = 0.80;
const TOPIC_SIZE: usize = 12;

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[derive(Clone, Copy)]
struct Neighbor {
    index: usize,
    cosine: f32,
}

impl Neighbor {
    fn order(&self, other: &Self) -> Ordering {
        other
            .cosine
            .total_cmp(&self.cosine)
            .then(self.index.cmp(&other.index))
    }

    fn offer(self, ranking: &mut Vec<Self>) {
        let position = ranking.partition_point(|existing| existing.order(&self).is_lt());
        if position < NEIGHBORS {
            ranking.insert(position, self);
            ranking.truncate(NEIGHBORS);
        }
    }
}

fn neighbors(docs: &[&IndexedDocument]) -> Vec<Vec<Neighbor>> {
    let mut rankings = vec![Vec::new(); docs.len()];
    for (i, a) in docs.iter().enumerate() {
        for (j, b) in docs.iter().enumerate().skip(i + 1) {
            let cosine = dot(&a.vector, &b.vector).clamp(-1., 1.);
            if cosine >= TOPIC_COSINE {
                Neighbor { index: j, cosine }.offer(&mut rankings[i]);
                Neighbor { index: i, cosine }.offer(&mut rankings[j]);
            }
        }
    }
    rankings
}

struct Group {
    members: Vec<usize>,
    sum: Vec<f32>,
    weight: f32,
}

fn clusters(docs: &[&IndexedDocument], rankings: &[Vec<Neighbor>]) -> Vec<Group> {
    let mut groups: Vec<_> = docs
        .iter()
        .enumerate()
        .map(|(i, doc)| Group {
            members: vec![i],
            sum: doc.vector.clone(),
            weight: 1.,
        })
        .collect();
    let mut owner: Vec<_> = (0..docs.len()).collect();
    let mut pairs = Vec::new();
    for (i, ranking) in rankings.iter().enumerate() {
        for n in ranking {
            pairs.push((n.cosine, i.min(n.index), i.max(n.index)));
        }
    }
    pairs.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    pairs.dedup_by_key(|p| (p.1, p.2));
    for (_, i, j) in pairs {
        let (a, b) = (owner[i], owner[j]);
        if a == b {
            continue;
        }
        let cohesion = dot(&groups[a].sum, &groups[b].sum) / (groups[a].weight * groups[b].weight);
        // Keep genuine duplicates together even in a collection bigger than a readable topic.
        if cohesion < TOPIC_COSINE
            || (groups[a].members.len() + groups[b].members.len() > TOPIC_SIZE && cohesion < 0.9999)
        {
            continue;
        }
        let members = std::mem::take(&mut groups[b].members);
        for &member in &members {
            owner[member] = a;
        }
        groups[a].members.extend(members);
        groups[a].weight += groups[b].weight;
        let sum = std::mem::take(&mut groups[b].sum);
        for (slot, value) in groups[a].sum.iter_mut().zip(sum) {
            *slot += value;
        }
    }
    groups.retain(|group| !group.members.is_empty());
    groups
}

/// Topic paths and undirected similar edges are canonicalized by route. Routes break numerical
/// ties and provide stable identifiers; neither routes nor titles contribute to a cosine score.
pub(super) fn organize(documents: &[IndexedDocument]) -> (Vec<Topic>, Vec<Similar>) {
    let mut docs: Vec<_> = documents.iter().collect();
    docs.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    let rankings = neighbors(&docs);
    let mut links = Vec::new();
    for (i, ranked) in rankings.iter().enumerate() {
        for n in ranked.iter().take(RELATED) {
            if n.index > i
                && n.cosine >= RELATED_COSINE
                && rankings[n.index]
                    .iter()
                    .take(RELATED)
                    .any(|other| other.index == i)
            {
                links.push(Similar {
                    source: docs[i].path.clone(),
                    target: docs[n.index].path.clone(),
                    score: n.cosine,
                });
            }
        }
    }
    links.sort_unstable_by(|a, b| (&a.source, &a.target).cmp(&(&b.source, &b.target)));

    let mut topics = Vec::new();
    for mut group in clusters(&docs, &rankings) {
        group.members.sort_unstable();
        let representative = group
            .members
            .iter()
            .copied()
            .max_by(|a, b| {
                dot(&group.sum, &docs[*a].vector)
                    .total_cmp(&dot(&group.sum, &docs[*b].vector))
                    .then(b.cmp(a))
            })
            .expect("groups have members");
        let doc = docs[representative];
        let digest = super::source::sha256(doc.path.as_bytes());
        topics.push(Topic {
            id: format!("topic-{digest:.16}"),
            title: doc.title.clone(),
            paths: group
                .members
                .iter()
                .map(|i| docs[*i].path.clone())
                .collect(),
        });
    }
    topics.sort_unstable_by(|a, b| (&a.title, &a.id).cmp(&(&b.title, &b.id)));
    (topics, links)
}

#[cfg(test)]
mod tests;
