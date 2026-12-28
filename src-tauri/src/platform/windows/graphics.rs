use crate::card::Card;
use windows::core::{w, PCWSTR};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_DESC1, DXGI_ADAPTER_FLAG_SOFTWARE,
};
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_LARGE, PDH_MORE_DATA,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

const MIB: u64 = 1 << 20;
// Cards with less of their own than this work in the memory of the computer.
const OWN: u64 = 1536 * MIB;

fn cards() -> Vec<DXGI_ADAPTER_DESC1> {
    let factory: Result<IDXGIFactory1, _> = unsafe { CreateDXGIFactory1() };
    let Ok(factory) = factory else {
        return Vec::new();
    };
    let all = (0..).map_while(|i| unsafe { factory.EnumAdapters1(i) }.ok());
    let told = all.filter_map(|a| unsafe { a.GetDesc1() }.ok());
    told.filter(|d| d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0)
        .collect()
}

// What a counter of Windows says for each of its instances.
fn counted(counter: PCWSTR) -> Option<Vec<(String, u64)>> {
    let (mut query, mut one) = (0isize, 0isize);
    unsafe {
        if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
            return None;
        }
        let mut read = || {
            if PdhAddEnglishCounterW(query, counter, 0, &mut one) != 0
                || PdhCollectQueryData(query) != 0
            {
                return None;
            }
            let (mut bytes, mut n) = (0u32, 0u32);
            let all = |bytes: &mut u32, n: &mut u32, to| {
                PdhGetFormattedCounterArrayW(one, PDH_FMT_LARGE, bytes, n, to)
            };
            if all(&mut bytes, &mut n, None) != PDH_MORE_DATA {
                return None;
            }
            // INVARIANT: the names lie behind the items in the same block, so it is as long as asked for and
            // aligned like an item.
            let size = std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let mut items =
                vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); (bytes as usize).div_ceil(size)];
            if all(&mut bytes, &mut n, Some(items.as_mut_ptr())) != 0 {
                return None;
            }
            let told = items.iter().take(n as usize).map(|i| {
                let name = i.szName.to_string().unwrap_or_default();
                (name, i.FmtValue.Anonymous.largeValue.max(0) as u64)
            });
            Some(told.collect())
        };
        let all = read();
        PdhCloseQuery(query);
        all
    }
}

fn free_of_computer() -> u64 {
    let mut m = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    match unsafe { GlobalMemoryStatusEx(&mut m) } {
        Ok(()) => m.ullAvailPhys,
        Err(_) => 0,
    }
}

// The card with the most memory of its own, which is the one that local models are run on.
fn best() -> Option<DXGI_ADAPTER_DESC1> {
    cards().into_iter().max_by_key(|d| d.DedicatedVideoMemory)
}

// Who made it, and which one it is.
pub fn card_id() -> Option<[u32; 2]> {
    best().map(|d| [d.VendorId, d.DeviceId])
}

// What all programs together have left of it.
pub fn card() -> Option<Card> {
    let best = best()?;
    let own = best.DedicatedVideoMemory as u64;
    let (all, counter) = match own >= OWN {
        true => (own, w!("\\GPU Adapter Memory(*)\\Dedicated Usage")),
        false => (
            best.SharedSystemMemory as u64,
            w!("\\GPU Adapter Memory(*)\\Shared Usage"),
        ),
    };
    let id = best.AdapterLuid;
    let name = format!("luid_0x{:08x}_0x{:08x}", id.HighPart, id.LowPart);
    let used: Vec<u64> = counted(counter)?
        .into_iter()
        .filter(|(n, _)| n.to_lowercase().starts_with(&name))
        .map(|(_, v)| v)
        .collect();
    if used.is_empty() {
        return None;
    }
    let free = all.saturating_sub(used.iter().sum());
    let free = match own >= OWN {
        true => free,
        false => free.min(free_of_computer()),
    };
    Some(Card {
        all: (all / MIB) as u32,
        free: (free / MIB) as u32,
    })
}
