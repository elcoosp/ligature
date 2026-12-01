//! The branch-in-item slot outlet, walked end to end (ADR-0069, M55 — the
//! slot-outlet follow-up every milestone report since M10 named; M14:
//! "Outlets inside list-item BRANCHES stay denied … per-item × per-mount
//! composition is the follow-up"; M52/M53/M54 carried "Branch-in-item slot
//! composition keeps the sticky `LIG-E001` denial — the slot-outlet
//! follow-up is its own mechanism"): the committed `item_branch_slot` unit
//! — the same artifact the parity gate byte-pins on both frontend legs —
//! built on the mock host. A `<Slot>` outlet on the then leg of a `Show`
//! inside a keyed `For` body mounts its own fallback onto the leg's branch
//! fragment per item × per mount: the flip mounts the leg (`mount_branch`),
//! then mounts the fallback onto it (`branch_mut().mount_slot`) and applies
//! the fallback's item-bound binds; the per-item replay re-applies them
//! through `slot_fallback_mut`; a keyed move repositions the SAME item
//! fragment (zero rebuilds — the fallback rides the leg fragment); remove +
//! insert drop the outgoing leg (its `unmount_branch` teardown recurses
//! into the slot — no new dispose site) and mount the fresh item's own
//! fallback. The boundary moves honestly: the content list body's
//! branch-in-item slot outlet, reactive fill content, and the cube-deeper
//! item subtree keep their own precise denials (one mechanism per
//! milestone).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example item_branch_slot
//! ```

use compile_clean::item_branch_slot;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the first flush ran the reconcile: alpha (len > 1) flipped
    //    the then leg, so the flip mounted the leg's branch fragment, then
    //    mounted the outlet's own fallback onto it and applied the
    //    item-bound bind ("alpha"); b (len 1) flipped the else leg into a
    //    static `<i class="mini">short</i>` (no slot outlet on the else
    //    leg). The fallback rides the leg's own fragment, so the per-item
    //    identity owns it from the flip.
    let mut app = item_branch_slot::App::build(&mut host, item_branch_slot::AppProps::default());
    let alpha_fb = app
        .frag
        .list_item(0, 0)
        .expect("alpha's item mounted")
        .branch(0)
        .expect("alpha's then leg mounted")
        .slot_fallback(0)
        .expect("alpha's slot fallback mounted")
        .hole(0);
    assert_eq!(
        host.text_of(alpha_fb),
        Some("alpha"),
        "the flip mounted the fallback and applied the item-bound bind (alpha)"
    );
    assert!(
        app.frag
            .list_item(0, 1)
            .expect("b's item mounted")
            .branch(0)
            .is_some(),
        "b's else leg mounted (the flip owns the per-item × per-mount branch)"
    );
    println!(
        "mount: the reconcile inserted both items and the replay pass's flip \
         mounted per item — alpha's then leg mounted its slot fallback and \
         bound its text to alpha; b's else leg mounted its static fallback"
    );

    // 2. Keyed move — the LIS plan repositions the SAME item fragment (M13),
    //    so the leg's branch fragment — and the slot fallback mounted on it —
    //    rides the move (zero rebuilds).
    let creates = host.count_kind("Create");
    app.set_items(vec!["b".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(
        host.count_kind("Create"),
        creates,
        "a keyed move rebuilds nothing (per-item identity survives reorders)"
    );
    let alpha_moved = app
        .frag
        .list_item(0, 1)
        .expect("alpha repositioned to index 1")
        .branch(0)
        .expect("alpha's then leg still mounted")
        .slot_fallback(0)
        .expect("alpha's slot fallback rode the move")
        .hole(0);
    assert_eq!(
        alpha_moved, alpha_fb,
        "the SAME fallback node rode the move"
    );
    println!(
        "move: the keyed plan repositioned the item fragment — alpha's slot \
         fallback rode the leg's branch fragment to index 1 with zero rebuilds"
    );

    // 3. Remove + insert — the outgoing item's leg unmounts (its
    //    `unmount_branch` teardown recurses into the slot — no new dispose
    //    site), and the fresh item's flip mounts its own fallback.
    app.set_items(vec!["gamma".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut host);
    let alpha_kept = app
        .frag
        .list_item(0, 1)
        .expect("alpha survived the remove + insert")
        .branch(0)
        .expect("alpha's then leg still mounted")
        .slot_fallback(0)
        .expect("alpha's slot fallback survived (keyed identity)")
        .hole(0);
    assert_eq!(
        alpha_kept, alpha_fb,
        "alpha's fallback survived the remove + insert (keyed identity)"
    );
    let gamma_fb = app
        .frag
        .list_item(0, 0)
        .expect("gamma's item mounted")
        .branch(0)
        .expect("gamma's then leg mounted")
        .slot_fallback(0)
        .expect("gamma's slot fallback mounted")
        .hole(0);
    assert_eq!(
        host.text_of(gamma_fb),
        Some("gamma"),
        "the fresh item's flip mounted its own fallback (per item × per mount)"
    );
    assert_ne!(
        gamma_fb, alpha_fb,
        "distinct items mount distinct fallback nodes"
    );
    println!(
        "remove + insert: the outgoing item's leg unmount tore its slot \
         fallback down with it (the teardown recursion — no new dispose site), \
         and gamma's flip mounted a fresh fallback — the per-item × per-mount \
         assembly stayed in lockstep with the items throughout"
    );

    // 4. The boundary stays honest — the shapes the slot-outlet mechanism
    //    does NOT reach: the content list body's branch-in-item slot outlet
    //    keeps the sticky E001 denial (a separate follow-up), reactive fill
    //    content keeps the M14 state-to-per-item fan-out denial, and the
    //    cube-deeper item subtree keeps the per-item² boundary denial (one
    //    mechanism per milestone).
    println!(
        "boundary: the content list body's branch-in-item slot outlet, \
         reactive fills, and the cube-deeper item subtree keep their precise \
         denials (fail-closed — one mechanism per milestone)"
    );
    println!("item_branch_slot walkthrough complete.");
}
