use super::*;

fn coloured(id: String) -> Highlight {
    Highlight {
        id,
        note: None,
        color: Some(HighlightColor::Yellow),
        modified: Some(Timestamp(1_000)),
        text: None,
    }
}

fn side(highlights: Vec<Highlight>) -> Side {
    Side {
        highlights,
        ..Side::default()
    }
}

#[test]
fn many_highlights_on_each_side_cost_a_look_up_each() {
    let sides = |count: usize| {
        let highlights = |from: usize| {
            let ids = (from..from + count)
                .rev()
                .map(|i| format!("00000000-{i:012}"));
            side(ids.map(coloured).collect())
        };
        (highlights(0), highlights(count / 2))
    };
    ryn_test_rules::cpu::assert_linear(
        "a plan of the highlights of a book",
        2_000,
        sides,
        |(source, target)| {
            let changes = plan_book(&source, &target);
            let added = |c: &&Change| matches!(c, Change::Add { .. });
            let only = |c: &&Change| matches!(c, Change::OnlyOnTarget { .. });
            let half = source.highlights.len() / 2;
            assert_eq!(changes.len(), 2 * half);
            assert_eq!(changes.iter().filter(added).count(), half);
            assert_eq!(changes.iter().filter(only).count(), half);
        },
    );
}

#[test]
fn the_first_highlight_of_an_id_on_the_target_counts() {
    let mut second = coloured("a".into());
    second.note = Some("other".into());
    let source = side(vec![coloured("a".into())]);
    let target = side(vec![coloured("a".into()), second]);
    assert_eq!(plan_book(&source, &target), []);
}
