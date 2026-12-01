//! The branch-mount fill coordination (M29, ADR-0043), walked end to end:
//! the committed `branch_fill_child` unit — the same artifact the parity
//! gate byte-pins on both frontend legs — built on the mock host. A fill
//! for an outlet inside the CHILD's own Show branch mounts at branch-mount
//! time through the registered `BranchFill` callback — the callback rides
//! the child's props (so it exists before the child's init flush), the
//! child's mounting arm invokes it INSTEAD of the fallback, a branch cycle
//! tears the fill down with the branch and re-invokes it on the fresh
//! mount, and the unfilled twin keeps the outlet's own fallback.
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example branch_fill_child
//! ```

use compile_clean::branch_fill_child;
use lig_runtime::SlotOrigin;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — both panels mount; the filled panel's branch slot table
    //    carries the parent-authored fill (the callback mounted it during
    //    the child's own build), the twin's carries the outlet's own
    //    fallback.
    let mut app = branch_fill_child::App::build(&mut host, branch_fill_child::AppProps::default());
    let filled = app.panel.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at branch mount"
    );
    assert!(
        filled.slot_fallback(0).is_none(),
        "the fallback yielded to the fill"
    );
    let bare = app.panel_2.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled outlet keeps its fallback"
    );
    println!(
        "mount: the fill rode the child's props, the child's mounting arm \
         invoked it instead of the fallback, and the unfilled twin kept its \
         own fallback"
    );

    // 2. Branch cycle on the filled panel — the unmount disposes the branch
    //    and the fill mounted into it; the remount re-invokes the callback
    //    and the fill comes back on the fresh branch, rebuilding exactly the
    //    surface the unmount destroyed (plus the fill's static text).
    let creates = host.count_kind("Create");
    let texts = host.count_kind("SetText");
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut host);
    assert!(
        !app.panel.frag.branch_is(0),
        "the branch unmounted with the fill"
    );
    let destroyed = host.count_kind("Destroy");
    assert!(destroyed > 0, "the branch and its fill were torn down");
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut host);
    let remounted = app.panel.frag.branch(0).expect("branch remounted");
    assert_eq!(
        remounted.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the callback re-mounts the fill on the fresh branch"
    );
    assert_eq!(
        host.count_kind("Create"),
        creates + destroyed,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    assert_eq!(
        host.count_kind("SetText"),
        texts + 1,
        "the fresh fill re-instantiated its static text"
    );
    println!(
        "branch cycle: the teardown disposed the fill with the branch and \
         the remount's callback rebuilt it on the fresh skeleton (balanced \
         create/destroy, the static text re-instantiated)"
    );

    // 3. The twin rode the whole cycle untouched — its fallback stayed
    //    mounted through the filled panel's flip.
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
    println!("twin: the unfilled outlet kept its fallback through the cycle");
}
