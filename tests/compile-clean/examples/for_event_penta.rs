//! Penta-list events, walked end to end (M37 — the per-item⁵ zone of the
//! E118 discipline): the committed `for_event_penta` unit — the same
//! artifact the parity gate byte-pins on both frontend legs — built on the
//! mock host. A keyed `For` inside a QUADRUPLY-NESTED keyed For body mounts
//! PER QUAD ITEM (the L5 reconcile addresses the quad item fragment's own
//! list table — the per-item-penta state is the fragment-per-item itself:
//! one outer index, one inner index, one cube index, one quad index, one
//! inner-inner-inner-inner index), the L5 binds apply with all five items
//! substituted, each L5 handler attaches per fresh
//! inner-inner-inner-inner item, and dispatch rides the
//! index-QUINT-addressed fire fn. Pre-M37 the shape denied with `LIG-E118`
//! at the handler's own span (fail-closed — per-item⁵ was the depth
//! lineage's next level, one level per mechanism milestone).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example for_event_penta
//! ```

use compile_clean::for_event_penta;
use lig_runtime::EvData;
use mock_host::{Commit, MockHost};

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the initial flush runs the outer keyed reconcile: one group
    //    mounts, the per-item replay calls the inner reconcile on the ITEM's
    //    own fragment, the inner replay calls the L3 reconcile on the INNER
    //    ITEM's own fragment, the cube replay calls the L4 reconcile on the
    //    CUBE ITEM's own fragment, and the quad replay calls the L5 reconcile
    //    on the QUAD ITEM's own fragment — alpha and beta mount as spans,
    //    each with its handler attached exactly once.
    let mut app = for_event_penta::generated::Penta::build(
        &mut host,
        for_event_penta::generated::PentaProps::default(),
    );
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    let li = outer.list_item(0, 0).expect("the li item mounted");
    let div = li.list_item(0, 0).expect("the div item mounted");
    let p = div.list_item(0, 0).expect("the p item mounted");
    assert_eq!(
        p.list_len(0),
        2,
        "alpha/beta mounted on the p fragment's own table"
    );
    let attaches = host
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        attaches, 2,
        "one attach per fresh inner-inner-inner-inner item"
    );
    println!(
        "mount: one group → one outer item → one li → one div → one p → its own L5 \
         table (alpha, beta), 2 attaches (one per span)"
    );

    // 2. Dispatch — the L5 fire fn addresses the LIVE quint through all five
    //    sources: the outer re-evaluated through `self`, the inner through
    //    the live outer item, the L3 through the live inner item, the L4
    //    through the live cube item, and the L5 through the live quad item.
    //    A stale index at ANY level returns as a no-op, never a panic.
    app.fire_f5_d0(&mut host, 0, 0, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "beta",
        "the quint (0, 0, 0, 0, 1) dispatched beta"
    );
    app.fire_f5_d0(&mut host, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "alpha",
        "the quint (0, 0, 0, 0, 0) dispatched alpha"
    );
    app.fire_f5_d0(&mut host, 3, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "a stale outer index is a no-op");
    app.fire_f5_d0(&mut host, 0, 9, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "a stale inner index is a no-op");
    app.fire_f5_d0(&mut host, 0, 0, 9, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "a stale cube index is a no-op");
    app.fire_f5_d0(&mut host, 0, 0, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "a stale quad index is a no-op");
    println!(
        "dispatch: fire_f5(0, 0, 0, 0, 1) → beta, fire_f5(0, 0, 0, 0, 0) → alpha, stale quints → no-op"
    );

    // 3. Penta fan-out — a fresh outer item mounts its own inner list, its
    //    li, the li's L3 table, the div's L4 table, and the p's L5 table with
    //    its own attach record (one reaction, N×M×K×J×L live items — the M14
    //    flush-scope discipline to the fifth power); the L5 handler
    //    dispatches the live quint through the same fire fn.
    app.set_groups(vec![
        vec![vec![vec![vec!["alpha".into(), "beta".into()]]]],
        vec![vec![vec![vec!["gamma".into()]]]],
    ]);
    lig_runtime::flush(&mut app, &mut host);
    let second = app
        .frag
        .list_item(0, 1)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh p mounted");
    assert_eq!(
        second.list_len(0),
        1,
        "gamma mounted on the fresh p's own table"
    );
    app.fire_f5_d0(&mut host, 1, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh penta dispatched");
    println!("fan-out: second group mounts per level, fire_f5(1, 0, 0, 0, 0) → gamma");

    // 4. Keyed L5 move + teardown — the L5 plan repositions the SAME
    //    fragments (LIS-stable: no remount), and the outer removal disposes
    //    every level with its item (the item teardown is recursive).
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec![vec!["beta".into(), "alpha".into()]]]],
        vec![vec![vec![vec!["gamma".into()]]]],
    ]);
    lig_runtime::flush(&mut app, &mut host);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved span's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L5 move repositions the same fragment"
    );
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(app.frag.list_len(0), 0, "the removal disposed every level");
    println!("move + teardown: beta repositioned 1 → 0 (same fragment), removal disposes all");

    // 5. Fresh remount — a new outer item re-mounts every level and
    //    re-attaches exactly once (never the disposed nodes), and dispatch
    //    rides the same index quint.
    app.set_groups(vec![vec![vec![vec![vec!["again".into()]]]]]);
    lig_runtime::flush(&mut app, &mut host);
    app.fire_f5_d0(&mut host, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live penta"
    );
    println!("remount: fresh L5 list mounts, fire_f5(0, 0, 0, 0, 0) → again");
}
