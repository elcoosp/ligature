//! The branch-in-item leg's fill-ref receiver on a COMPOSED list body,
//! walked end to end (ADR-0068, M54 — the M53 report's "Remaining gaps /
//! risks" first bullet, quoted: "A `ref` in a branch-in-item leg's
//! branch-fill on a COMPOSED list body keeps the precise denial — the
//! receiver rides the DIRECT item replay's branch arm ... a composed list
//! body's reconcile owns its own apply fn ... so the pull's moment is the
//! composed apply's flip arm — a follow-up of its own"; and the CHANGELOG
//! M53 entry's same line: "the composed reconcile's own apply fn wires the
//! pull in a follow-up"): the committed `item_branch_fill_ref_composed`
//! unit — the same artifact the parity gate byte-pins on both frontend legs
//! — built on the mock host. The For lives on the mounted then-leg of App's
//! `Show when={on}` (the M8 list-in-branch shape), so its reconcile is the
//! receiver-parameterized associated fn (no `self`); the per-item × per-mount
//! ref store threads as a `&mut Vec` param, the keyed plan mirrors it WITHOUT
//! pulling (insert `None`, move repositions, remove drops), and the shared
//! `apply_item_f`'s flip arm pulls the capture per item × per mount (the
//! build moment) with the replay re-pulling per pass. The boundary moves
//! honestly: slot composition, reactive fills, the cube-deeper item subtree,
//! and the branch-unmount drain of the leg ref store keep their own precise
//! gaps (one mechanism per milestone).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example item_branch_fill_ref_composed
//! ```

use compile_clean::item_branch_fill_ref_composed;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the first flush mounted App's Show (on=true) and ran the
    //    composed For's reconcile over rows=["alpha","b"]: alpha (len > 1)
    //    flipped the then leg, so the shared apply's flip arm mounted the
    //    then template, built the Panel, attached it at the leg's use hole,
    //    stored it at the item slot, AND pulled the fill ref into the
    //    per-item × per-mount ref store; b flipped the else leg into a Badge
    //    (no fill ref on the else leg). The ref slot for b stays None.
    let mut app = item_branch_fill_ref_composed::App::build(
        &mut host,
        item_branch_fill_ref_composed::AppProps::default(),
    );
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
        app.ref_mark_f4_d0[0],
        Some(alpha_fill),
        "the composed apply's flip arm pulled the capture per item × per mount (alpha)"
    );
    assert_eq!(
        app.ref_mark_f4_d0[1], None,
        "b's ref slot stays None (the else leg carries no fill ref)"
    );
    println!(
        "mount: the composed reconcile inserted both items and the shared \
         apply's flip arm mounted per item — alpha's then leg built a Panel \
         AND pulled its fill ref into ref_mark_f4_d0[0]; b's else leg built a \
         Badge, its ref slot stays None"
    );

    // 2. Keyed move — the LIS plan repositions the SAME instance (M13) and the
    //    ref entry repositions with it: the capture rides the instance's own
    //    fragment, so the pull address moves with the item (zero rebuilds).
    let creates = host.count_kind("Create");
    app.set_rows(vec!["b".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(
        host.count_kind("Create"),
        creates,
        "a keyed move rebuilds nothing (per-item identity survives reorders)"
    );
    assert_eq!(
        app.ref_mark_f4_d0[1],
        Some(alpha_fill),
        "the composed move mirror repositioned the ref entry with the item"
    );
    assert_eq!(
        app.ref_mark_f4_d0[0], None,
        "b's ref slot stays None after the move"
    );
    println!(
        "move: the composed keyed plan repositioned the ref store with the \
         item — alpha's capture now lives at index 1 with zero rebuilds"
    );

    // 3. Remove + insert — the outgoing item's ref entry drops with the item
    //    (the remove mirror), and the fresh item's flip pulls its own capture
    //    (per item × per mount).
    app.set_rows(vec!["gamma".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(
        app.ref_mark_f4_d0[1],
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
        app.ref_mark_f4_d0[0],
        Some(gamma_fill),
        "the fresh item's flip pulled its own capture"
    );
    assert_ne!(
        gamma_fill, alpha_fill,
        "distinct items capture distinct nodes"
    );
    println!(
        "remove + insert: the outgoing item's ref entry dropped with it, and \
         gamma's flip pulled a fresh capture into ref_mark_f4_d0[0] — the ref \
         store stayed in lockstep with the items throughout"
    );

    // 4. The boundary stays honest — the shapes the composed receiver does NOT
    //    reach: branch-in-item slot composition keeps the sticky E001 denial,
    //    reactive fill content keeps the M14 state-to-per-item fan-out denial,
    //    the cube-deeper item subtree keeps the per-item² boundary denial, and
    //    the branch-unmount drain of the leg ref store is a carried dispose-path
    //    gap (the M53 direct demo never exercised the unmount either — one
    //    mechanism per milestone).
    println!(
        "boundary: slot composition, reactive fills, the cube-deeper item \
         subtree, and the branch-unmount leg-ref drain keep their precise gaps \
         (fail-closed or carried — one mechanism per milestone)"
    );
    println!("item_branch_fill_ref_composed walkthrough complete.");
}
