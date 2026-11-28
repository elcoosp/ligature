//! Cube-list events, walked end to end (M30 — the per-item³ zone of the
//! E118 discipline): the committed `for_event_cube` unit — the same artifact
//! the parity gate byte-pins on both frontend legs — built on the mock host.
//! A keyed `For` inside a NESTED keyed For body mounts PER INNER ITEM (the
//! L3 reconcile addresses the inner item fragment's own list table — the
//! per-item-cube state is the fragment-per-item itself: one outer index, one
//! inner index, one inner-inner index), the L3 binds apply with all three
//! items substituted, each L3 handler attaches per fresh inner-inner item,
//! and dispatch rides the index-TRIPLE-addressed fire fn. Pre-M30 the shape
//! denied with `LIG-E118` at the handler's own span (fail-closed — per-item³
//! was the named next level of the M28 mechanism).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example for_event_cube
//! ```

use compile_clean::for_event_cube;
use lig_runtime::EvData;
use mock_host::{Commit, MockHost};

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the initial flush runs the outer keyed reconcile: one group
    //    mounts, the per-item replay calls the inner reconcile on the ITEM's
    //    own fragment, and the inner replay calls the L3 reconcile on the
    //    INNER ITEM's own fragment — alpha and beta mount as spans, each
    //    with its handler attached exactly once.
    let mut app = for_event_cube::generated::Cube::build(
        &mut host,
        for_event_cube::generated::CubeProps::default(),
    );
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        2,
        "alpha/beta mounted on the li fragment's own table"
    );
    let attaches = host
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(attaches, 2, "one attach per fresh inner-inner item");
    println!(
        "mount: one group → one outer item → one li → its own L3 table \
         (alpha, beta), 2 attaches (one per span)"
    );

    // 2. Dispatch — the L3 fire fn addresses the LIVE triple through all
    //    three sources: the outer re-evaluated through `self`, the inner
    //    through the live outer item, the L3 through the live inner item. A
    //    stale index at ANY level returns as a no-op, never a panic.
    app.fire_f3_d0(&mut host, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the triple (0, 0, 1) dispatched beta");
    app.fire_f3_d0(&mut host, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "the triple (0, 0, 0) dispatched alpha");
    app.fire_f3_d0(&mut host, 3, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "a stale outer index is a no-op");
    app.fire_f3_d0(&mut host, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "a stale inner index is a no-op");
    println!("dispatch: fire_f3(0, 0, 1) → beta, fire_f3(0, 0, 0) → alpha, stale triples → no-op");

    // 3. Cube fan-out — a fresh outer item mounts its own inner list, its
    //    li, and the li's L3 table with its own attach record (one reaction,
    //    N×M×K live items — the M14 flush-scope discipline cubed); the L3
    //    handler dispatches the live triple through the same fire fn.
    app.set_groups(vec![
        vec![vec!["alpha".into(), "beta".into()]],
        vec![vec!["gamma".into()]],
    ]);
    lig_runtime::flush(&mut app, &mut host);
    let second = app
        .frag
        .list_item(0, 1)
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh li mounted");
    assert_eq!(
        second.list_len(0),
        1,
        "gamma mounted on the fresh li's own table"
    );
    app.fire_f3_d0(&mut host, 1, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh triple dispatched");
    println!("fan-out: second group mounts per level, fire_f3(1, 0, 0) → gamma");

    // 4. Keyed L3 move + teardown — the L3 plan repositions the SAME
    //    fragments (LIS-stable: no remount), and the outer removal disposes
    //    every level with its item (the item teardown is recursive).
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec!["beta".into(), "alpha".into()]],
        vec![vec!["gamma".into()]],
    ]);
    lig_runtime::flush(&mut app, &mut host);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved span's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L3 move repositions the same fragment"
    );
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(app.frag.list_len(0), 0, "the removal disposed every level");
    println!("move + teardown: beta repositioned 1 → 0 (same fragment), removal disposes all");

    // 5. Fresh remount — a new outer item re-mounts every level and
    //    re-attaches exactly once (never the disposed nodes), and dispatch
    //    rides the same index triple.
    app.set_groups(vec![vec![vec!["again".into()]]]);
    lig_runtime::flush(&mut app, &mut host);
    app.fire_f3_d0(&mut host, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live triple"
    );
    println!("remount: fresh L3 list mounts, fire_f3(0, 0, 0) → again");
}
