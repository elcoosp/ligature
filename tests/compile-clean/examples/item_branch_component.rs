//! The branch-in-item component lift, walked end to end (ADR-0066 — the
//! M51 report's carried bullet, quoted: "the frontends deny its component
//! uses outright, so the receiver is unreachable until a frontend lift of
//! its own (one mechanism per milestone)"): the committed
//! `item_branch_component` unit — the same artifact the parity gate
//! byte-pins on both frontend legs — built on the mock host. A use on EACH
//! leg of an item branch (the then leg's `Panel`, the else leg's `Badge`):
//! the item replay's branch arm builds per item × per mount (the M27 arm
//! grows the M10 rebuild — build + attach at the leg hole + store at the
//! item slot), the keyed plan mirrors BOTH stores without building (insert
//! slots `None`, remove tears down, move repositions with the LIS-stable
//! instance), and the per-item props re-apply per replay pass through the
//! flip helpers. The boundary moves honestly: state-reading props, reactive
//! fill content, slot composition, leg-of-leg subtrees, and the fill-ref
//! receiver keep their own precise denials (one mechanism per milestone).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example item_branch_component
//! ```

use compile_clean::item_branch_component;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the first flush ran the reconcile: alpha (len > 1) flipped
    //    the then leg, so the branch arm mounted the then template, built
    //    the Panel, attached it at the leg's use hole, and stored it at the
    //    item slot; b flipped the else leg into a Badge. The props applied
    //    in the same replay pass (the replay helper's children call).
    let mut app =
        item_branch_component::App::build(&mut host, item_branch_component::AppProps::default());
    assert_eq!(app.panel.len(), 2, "the then store stays in lockstep");
    assert_eq!(app.badge.len(), 2, "the else store stays in lockstep");
    assert!(
        app.panel[0].is_some() && app.badge[0].is_none(),
        "alpha's flip is on: only the then leg built"
    );
    assert!(
        app.panel[1].is_none() && app.badge[1].is_some(),
        "b's flip is off: only the else leg built"
    );
    assert_eq!(
        host.text_of(app.panel[0].as_ref().expect("alpha").frag.hole(0)),
        Some("alpha"),
        "the then instance's per-item props applied at the flip"
    );
    assert_eq!(
        host.text_of(app.badge[1].as_ref().expect("b's badge").frag.hole(0)),
        Some("b"),
        "the else instance's per-item props applied at the flip"
    );
    println!(
        "mount: the reconcile inserted both items and the replay pass's flip \
         mounted per item — alpha's then leg built a Panel, b's else leg built \
         a Badge, each stored in its own Vec<Option<Child>> slot"
    );

    // 2. Keyed move — the LIS plan repositions the SAME instances with their
    //    items (the move mirrors, zero rebuilds): both stores and the leg
    //    tracker ride the move whole.
    let creates = host.count_kind("Create");
    let alpha_node = app.panel[0]
        .as_ref()
        .expect("alpha before the move")
        .frag
        .hole(0);
    app.set_items(vec!["b".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(
        host.count_kind("Create"),
        creates,
        "a keyed move rebuilds nothing (per-item identity survives reorders)"
    );
    assert_eq!(
        app.panel[1]
            .as_ref()
            .expect("alpha repositioned")
            .frag
            .hole(0),
        alpha_node,
        "the move mirror repositioned the SAME instance (its nodes rode along)"
    );
    println!(
        "move: the keyed plan repositioned both stores and the leg tracker \
         with the items — the same Panel instance now lives at index 1 with \
         zero rebuilds"
    );

    // 3. Remove + insert — alpha tears down with its store entries (the
    //    remove mirror walks BOTH stores and the tracker); "c" inserts: the
    //    plan slots `None` into both stores and the replay pass's flip
    //    mounts the else leg, building the Badge with the fresh item's
    //    props in the same pass.
    let destroys = host.count_kind("Destroy");
    app.set_items(vec!["b".into(), "c".into()]);
    lig_runtime::flush(&mut app, &mut host);
    assert!(
        host.count_kind("Destroy") > destroys,
        "the removed item's instance tore down with the item"
    );
    assert!(
        app.panel[1].is_none() && app.badge[1].is_some(),
        "the fresh item's flip is off: the else leg built at the insert's replay pass"
    );
    assert_eq!(
        host.text_of(app.badge[1].as_ref().expect("c's badge").frag.hole(0)),
        Some("c"),
        "the fresh item's props applied in the same replay pass that mounted its flip"
    );
    println!(
        "remove + insert: alpha's Panel tore down with its store entries, and \
         c's insert rode the replay pass's flip into a fresh Badge — the \
         stores stayed in lockstep with the items throughout"
    );

    // 4. The boundary stays honest — the shapes the lift does NOT reach:
    //    state-reading props and reactive fill content keep the M14
    //    state-to-per-item fan-out denial, slot composition keeps the
    //    sticky E001 denial, a leg-of-leg keeps the structural denial, and
    //    a fill ref on a leg use keeps the receiver denial (the M51
    //    backstop, redrawn — the receiver is the next mechanism).
    println!(
        "boundary: state-reading props and reactive fills keep the fan-out \
         denial; slot composition keeps LIG-E001; a leg-of-leg keeps the \
         structural denial; a fill ref on a leg use keeps the receiver \
         denial (fail-closed — one mechanism per milestone)"
    );
    println!("item_branch_component walkthrough complete.");
}
