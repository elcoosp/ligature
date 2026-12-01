//! The event lift for branch-fill content, walked end to end (ADR-0054 — the
//! M39 report's FIRST carried gap: "Events and refs in branch-mount fills
//! keep the precise denial — the callback cannot attach parent-owned records
//! or capture parent refs (ADR-0024 §4); their protocol (a record channel
//! keyed per branch mount) stays a real design, unstarted"): the committed
//! `branch_fill_event` unit — the same artifact the parity gate byte-pins on
//! both frontend legs — built on the mock host. An event handler
//! (`onClick={() => setTag("y")}`) inside a branch-outlet fill compiles: the
//! parent's callback mounts the fill AND attaches the parent-owned record
//! through the record channel keyed per branch mount
//! (`Fragment::attach_forward` on the mounted fill's own fragment — the
//! parent's `HandlerId` rides as compile-time data, and the attach is
//! idempotent per mount so the value tick's re-runs never duplicate the host
//! commit). Dispatch resolves through `Fragment::forward` and rides the
//! PARENT's fire fn — the parent's effect arm runs the parent's setter, and
//! the fill's node never marks the child's schedule. A child-driven branch
//! cycle drops the record with the fill fragment and re-attaches it on the
//! fresh mount. The html half (ADR-0061) and the ref half (ADR-0062,
//! the parent-state channel) rode their own lifts — the boundary moves,
//! it does not disappear.
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example branch_fill_event
//! ```

use compile_clean::branch_fill_event;
use lig_runtime::{EvData, EventKind, HandlerId};
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the child's build-time branch mount invokes the registered
    //    callback: the skeleton mounts AND the record attaches on the fill's
    //    own fragment. The record's handler id belongs to the PARENT's
    //    reaction set (App_R2_FX) — the child's schedule never sees it.
    let mut app = branch_fill_event::App::build(&mut host, branch_fill_event::AppProps::default());
    assert_eq!(app.tag, "x", "initial signal value");
    let branch = app
        .panel
        .frag
        .branch(0)
        .expect("the branch mounted at build");
    let fill = branch.slot_fill(0).expect("the event fill mounted");
    let node = fill.hole(0);
    assert_eq!(
        fill.forward(node, EventKind::Click),
        Some(HandlerId(2)),
        "the record channel resolves the parent-owned handler id"
    );
    assert!(
        !app.panel
            .frag
            .branch_mut(0)
            .and_then(|b| b.slot_fill_mut(0))
            .expect("the event fill mounted")
            .dispatch(node, EventKind::Click),
        "the forwarded record never marks the fill's own schedule"
    );
    println!(
        "mount: the callback mounted the parent-authored skeleton and \
         attached the parent-owned click record on the fill's own fragment \
         (the record channel keyed per branch mount)"
    );

    // 2. Dispatch — the driver resolves the record through `forward` and
    //    calls the PARENT's fire fn: the parent's effect arm runs the
    //    parent's setter (`set_tag`), the checked flush converges, and the
    //    handler's write never touched the child's schedule.
    app.fire_2(&mut host, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.tag, "y", "the parent's handler dispatched");
    println!(
        "dispatch: Fragment::forward resolved the record → the parent's \
         fire_2 ran the parent's effect arm → tag = \"y\""
    );

    // 3. Child-driven branch cycle — the unmount tears the fill down (the
    //    record dies with the fill fragment); the remount re-runs the
    //    callback, and `attach_forward` re-attaches on the fresh fragment.
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut host);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch remounted");
    let fill = branch.slot_fill(0).expect("the event fill remounted");
    let node = fill.hole(0);
    assert_eq!(
        fill.forward(node, EventKind::Click),
        Some(HandlerId(2)),
        "the record re-attached on the fresh mount"
    );
    app.fire_2(&mut host, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.tag, "y",
        "the fresh record dispatches through the parent"
    );
    println!(
        "branch cycle: unmount dropped the record with the fill fragment; \
         the remount re-attached it and the parent's fire fn dispatches again"
    );

    // 4. The unfilled twin rode the whole story untouched — its outlet keeps
    //    its own fallback, record-free (the M29 fill-first discipline,
    //    byte-for-behavior).
    let twin = app.panel_2.frag.branch(0).expect("the twin branch mounted");
    assert!(twin.slot_fill(0).is_none(), "the unfilled twin has no fill");
    println!("twin: unfilled outlet kept its fallback through the whole cycle");
}
