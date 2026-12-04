use super::*;

fn doc(path: &str, coordinates: &[f32]) -> IndexedDocument {
    let norm = coordinates.iter().map(|x| x * x).sum::<f32>().sqrt();
    IndexedDocument {
        title: format!("Page {path}"),
        path: path.into(),
        vector: coordinates.iter().map(|v| v / norm).collect(),
    }
}

#[test]
fn groups_by_meaning_across_folders_and_uses_a_representative_title() {
    let mut docs = vec![
        doc("api/a", &[1., 0.1, 0.]),
        doc("web/b", &[1., 0., 0.]),
        doc("api/c", &[1., -0.1, 0.]),
        doc("web/d", &[0., 0., 1.]),
        doc("api/e", &[0., 0.1, 1.]),
    ];
    let (topics, links) = organize(&docs);
    assert_eq!(topics.len(), 2);
    let topic = topics.iter().find(|t| t.paths.len() == 3).unwrap();
    assert_eq!(topic.title, "Page web/b");
    assert_eq!(topic.paths, ["api/a", "api/c", "web/b"]);
    assert_eq!(links.len(), 4);
    assert!(
        links
            .iter()
            .all(|l| l.source < l.target && l.score >= RELATED_COSINE)
    );
    docs.reverse();
    assert_eq!(organize(&docs), (topics, links));
}

#[test]
fn dissimilar_and_empty_collections_have_no_invented_neighbors() {
    assert_eq!(organize(&[]), (vec![], vec![]));
    let docs = [
        doc("one", &[1., 0.]),
        doc("two", &[0., 1.]),
        doc("three", &[-1., 0.]),
    ];
    for length in 1..=docs.len() {
        let (topics, links) = organize(&docs[..length]);
        assert_eq!(topics.len(), length);
        assert!(topics.iter().all(|t| t.paths.len() == 1));
        assert!(links.is_empty());
    }
}

#[test]
fn an_intermediate_neighbor_does_not_join_unrelated_topics() {
    let docs = [
        doc("one", &[0.8, 0.6]),
        doc("two", &[1., 0.]),
        doc("three", &[0.8, -0.6]),
    ];
    let (topics, _) = organize(&docs);
    assert_eq!(topics.len(), 2);
    assert!(topics.iter().all(|t| t.paths.len() < 3));
}

#[test]
fn identical_documents_keep_their_paths_and_edges_stay_reciprocal_and_sparse() {
    let docs: Vec<_> = (0..30)
        .map(|i| doc(&format!("page-{i:02}"), &[1., 0.]))
        .collect();
    let (topics, links) = organize(&docs);
    assert_eq!(topics.len(), 1);
    assert_eq!(topics[0].paths.len(), 30);
    assert_eq!(topics[0].title, "Page page-00");
    assert_eq!(links.len(), 6); // The first four paths mutually choose their three closest peers.
    assert!(links.iter().all(|l| l.score.to_bits() == 1.0_f32.to_bits()));
}

#[test]
fn broader_topic_membership_is_distinct_from_a_close_pair() {
    let docs = [doc("one", &[1., 0.]), doc("two", &[0.77, 0.638])];
    let (topics, links) = organize(&docs);
    assert_eq!(topics.len(), 1);
    assert!(links.is_empty());
}

#[test]
fn sizable_collections_of_related_but_distinct_pages_remain_browsable() {
    let docs: Vec<_> = (0..20)
        .map(|i| {
            let mut axes = vec![0.; 21];
            axes[0] = 1.;
            axes[i + 1] = 0.25;
            doc(&format!("page-{i:02}"), &axes)
        })
        .collect();
    let (topics, _) = organize(&docs);
    assert!(topics.len() > 1);
    assert_eq!(
        topics.iter().map(|topic| topic.paths.len()).sum::<usize>(),
        docs.len()
    );
    assert!(topics.iter().all(|topic| topic.paths.len() <= TOPIC_SIZE));
}
