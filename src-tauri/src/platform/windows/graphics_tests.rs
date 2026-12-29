use super::*;

fn id(low: u32) -> LUID {
    LUID {
        LowPart: low,
        HighPart: 0,
    }
}

fn counts() -> Vec<(String, u64)> {
    let one = |low: &str, v| (format!("luid_0x00000000_0x{low}_phys_0"), v);
    vec![
        one("00016C3A", 7),
        one("0001481B", 14_000),
        one("0001481B", 500),
    ]
}

#[test]
fn a_card_that_is_listed_twice_is_read_where_it_is_counted() {
    assert_eq!(taken(&[id(0x1481b), id(0x1fce3)], &counts()), Some(14_500));
    assert_eq!(taken(&[id(0x1fce3), id(0x1481b)], &counts()), Some(14_500));
    assert_eq!(taken(&[id(0x16c3a)], &counts()), Some(7));
}

#[test]
fn nothing_is_said_of_a_card_nobody_counts() {
    assert_eq!(taken(&[id(0x1fce3)], &counts()), None);
    assert_eq!(taken(&[], &counts()), None);
}

#[test]
fn the_stand_in_of_windows_is_no_card() {
    let one = |vendor, flags: i32| DXGI_ADAPTER_DESC1 {
        VendorId: vendor,
        Flags: flags as u32,
        ..Default::default()
    };
    assert!(real(&one(0x10de, 0)));
    assert!(!real(&one(MICROSOFT, 0)));
    assert!(!real(&one(MICROSOFT, DXGI_ADAPTER_FLAG_SOFTWARE.0)));
    assert!(!real(&one(0x10de, DXGI_ADAPTER_FLAG_SOFTWARE.0)));
}

#[test]
fn the_best_card_of_this_computer_has_a_count() {
    let Some(best) = best().first().copied() else {
        eprintln!("SKIPPED: no graphics card here");
        return;
    };
    let name = String::from_utf16_lossy(&best.Description);
    let c = card().unwrap_or_else(|| panic!("nothing is counted for {name:?} {:x}", best.VendorId));
    assert!(c.free <= c.all, "{c:?}");
}
