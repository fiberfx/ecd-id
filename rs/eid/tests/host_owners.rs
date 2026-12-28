//! The registry's host systems: `fvm` and `tvm`, each homed on the host it is named for. An owner of a host's own
//! records starts there and nowhere else, and the systems homed elsewhere, or nowhere, are as they were. The tests'
//! names begin with `registry_`, by which the gate eid-registry of rows/eid.rows.sh selects them.

mod common;

use std::sync::Arc;

use common::repo_registry;
use eid::{Allocator, Code, ManualClock, MemoryStore, Refusal, State};

const T0: u64 = 1_795_271_400_000;

fn code(text: &str) -> Code {
    Code::parse(text).unwrap()
}

#[test]
fn registry_each_host_system_starts_on_its_own_host_and_nowhere_else() {
    let reg = repo_registry();
    for (system, home, other) in [("fvm", "fvm", "tvm"), ("tvm", "tvm", "fvm")] {
        let row = reg.system(code(system)).expect("the system's row");
        assert_eq!(
            (row.home.as_str(), row.state),
            (home, State::Live),
            "{system}"
        );
        for kind in ["cor", "req"] {
            assert!(
                reg.kind(code(system), code(kind)).is_some(),
                "{system} {kind}"
            );
        }
        assert!(
            reg.kind(code(system), code("job")).is_none(),
            "{system} registers no job"
        );
        let clock = Arc::new(ManualClock::new(T0));
        let started = Allocator::start(
            &reg,
            code(system),
            home,
            Arc::new(MemoryStore::new()),
            clock.clone(),
            1,
        );
        assert!(started.is_ok(), "{system} at {home}");
        for elsewhere in [other, "m5", "-", ""] {
            let refused = Allocator::start(
                &reg,
                code(system),
                elsewhere,
                Arc::new(MemoryStore::new()),
                clock.clone(),
                1,
            )
            .err();
            assert_eq!(refused, Some(Refusal::NotHome), "{system} at {elsewhere:?}");
        }
    }
    println!(
        "registry: fvm starts on fvm and tvm on tvm; each is refused on the other host, on m5 and with no home"
    );
}

#[test]
fn registry_the_systems_homed_elsewhere_or_nowhere_are_as_they_were() {
    let reg = repo_registry();
    for (system, home) in [
        ("mxe", "m5"),
        ("kan", "m5"),
        ("llm", "m5"),
        ("mxc", "m5"),
        ("app", "echd-os"),
        ("emq", "-"),
        ("fvx", "-"),
        ("mxr", "-"),
        ("ecd", "-"),
    ] {
        assert_eq!(
            reg.system(code(system)).expect("the system's row").home,
            home,
            "{system}"
        );
    }
    // A host is no home of another system: the fence that kept an owner off these hosts still stands for them.
    let clock = Arc::new(ManualClock::new(T0));
    for system in ["mxe", "kan", "app", "emq", "fvx"] {
        for host in ["fvm", "tvm"] {
            let refused = Allocator::start(
                &reg,
                code(system),
                host,
                Arc::new(MemoryStore::new()),
                clock.clone(),
                1,
            )
            .err();
            assert_eq!(refused, Some(Refusal::NotHome), "{system} at {host}");
        }
    }
}
