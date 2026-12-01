//! The branch-in-item leg's fill-ref receiver, walked end to end (ADR-0067,
//! M53 — the M52 report's "Remaining gaps / risks" first bullet, quoted:
//! "The branch-in-item leg's fill-ref receiver keeps the precise denial —
//! the M52 lift admits the uses, the per-item × per-mount store does not
//! deliver fill refs yet (the receiver is the next mechanism)"): the
//! committed `item_branch_fill_ref` unit — the same artifact the parity
//! gate byte-pins on both frontend legs — built on the mock host. A `ref`
//! in the branch-mount fill of the then leg's `Panel` use delivers per item
//! × per mount: the flip's `branch_use_build` helper pulls the capture at
//! the build moment (the instance builds per item × per mount, not at the
//! reconcile insert), the keyed plan mirrors the ref store WITHOUT pulling
//! (insert `None`, move repositions, remove drops), and the replay's
//! `branch_use_replay` re-pulls per pass. The boundary moves honestly: the
//! composed list body's leg-use fill ref, slot composition, reactive fills,
//! and the cube-deeper item subtree keep their own precise denials (one
//! mechanism per milestone).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example item_branch_fill_ref
//! ```

use compile_clean::item_branch_fill_ref;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the first flush ran the reconcile: alpha (len > 1) flipped
    //    the then leg, so the branch arm mounted the then template, built the
    //    Panel, attached it at the leg's use hole, stored it at the item
    //    slot, AND pulled the fill ref into the per-item × per-mount ref
    //    store; b flipped the else leg into a Badge (no fill ref on the else
    //    leg). The ref slot for b stays None (the else leg never built a
    //    Panel).
    let mut app =
        item_branch_fill_ref::App::build(&mut host, item_branch_fill_ref::AppProps::default());
    assert_eq!(app.panel.len(), 2, "the then-leg store tracks both items");
    assert_eq!(app.badge.len(), 2, "the else-leg store tracks both items");
    let alpha_fill = app.panel[0]
        .as_ref()
        .expect("alpha's then leg mounted")
        .frag
        .branch(0)
        .expect("alpha's Panel branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f3_d0[0],
        Some(alpha_fill),
        "the flip's pull landed the capture per item × per mount (alpha)"
    );
    assert_eq!(
        app.ref_mark_f3_d0[1], None,
        "b's ref slot stays None (the else leg carries no fill ref)"
    );
    println!(
        "mount: the reconcile inserted both items and the replay pass's flip \
         mounted per item — alpha's then leg built a Panel AND pulled its fill \
         ref into ref_mark_f3_d0[0]; b's else leg built a Badge, its ref slot \
         stays None"
    );

    // 2. Keyed move — the LIS plan repositions the SAME instance (M13) and the
    //    ref entry repositions with it: the capture rides the instance's own
    //    fragment, so the pull address moves with the item (zero rebuilds).
    let creates = host.count_kind("Create");
    app.set_items(vec!["b".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(
        host.count_kind("Create"),
        creates,
        "a keyed move rebuilds nothing (per-item identity survives reorders)"
    );
    assert_eq!(
        app.ref_mark_f3_d0[1],
        Some(alpha_fill),
        "the move mirror repositioned the ref entry with the item"
    );
    assert_eq!(
        app.ref_mark_f3_d0[0], None,
        "b's ref slot stays None after the move"
    );
    println!(
        "move: the keyed plan repositioned the ref store with the item — \
         alpha's capture now lives at index 1 with zero rebuilds"
    );

    // 3. Remove + insert — the outgoing item's ref entry drops with the item
    //    (the remove mirror), and the fresh item's flip pulls its own capture
    //    (per item × per mount).
    app.set_items(vec!["gamma".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(
        app.ref_mark_f3_d0[1],
        Some(alpha_fill),
        "alpha's ref entry survived the remove + insert (keyed identity)"
    );
    let gamma_fill = app.panel[0]
        .as_ref()
        .expect("gamma's then leg mounted")
        .frag
        .branch(0)
        .expect("gamma's Panel branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f3_d0[0],
        Some(gamma_fill),
        "the fresh item's flip pulled its own capture"
    );
    assert_ne!(
        gamma_fill, alpha_fill,
        "distinct items capture distinct nodes"
    );
    println!(
        "remove + insert: the outgoing item's ref entry dropped with it, and \
         gamma's flip pulled a fresh capture into ref_mark_f3_d0[0] — the ref \
         store stayed in lockstep with the items throughout"
    );

    // 4. The boundary stays honest — the shapes the receiver does NOT reach:
    //    branch-in-item slot composition keeps the sticky E001 denial, reactive
    //    fill content keeps the M14 state-to-per-item fan-out denial, and the
    //    cube-deeper item subtree keeps the per-item² boundary denial (one
    //    mechanism per milestone). The composed list body's leg-use fill ref —
    //    the M53 remaining-gap this demo named as denied — now admits through
    //    the composed reconcile's own apply fn (ADR-0068, M54; see the
    //    `item_branch_fill_ref_composed` walkthrough).
    println!(
        "boundary: slot composition, reactive fills, and the cube-deeper item \
         subtree keep their precise denials (fail-closed — one mechanism per \
         milestone); the composed-leg fill ref the M53 demo named as denied \
         now admits (ADR-0068, M54)"
    );
    println!("item_branch_fill_ref walkthrough complete.");
}
