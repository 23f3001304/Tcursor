// A trial can be told to keep off the card while somebody else needs it.
#[cfg(test)]
pub fn small_chip() -> bool {
    std::env::var_os("TCURSOR_SMALL_CHIP").is_some()
}

// A build machine has no card: Windows then draws with the processor.
#[cfg(test)]
fn no_chip() -> bool {
    std::env::var_os("TCURSOR_NO_CHIP").is_some()
}

#[cfg(not(test))]
fn no_chip() -> bool {
    false
}

fn power() -> wgpu::PowerPreference {
    #[cfg(test)]
    if small_chip() {
        return wgpu::PowerPreference::LowPower;
    }
    wgpu::PowerPreference::HighPerformance
}

// Asking every backend at once also starts the slowest ones, which takes over a second.
pub(super) fn adapter() -> Option<wgpu::Adapter> {
    let ways = if no_chip() {
        [wgpu::Backends::DX12; 2]
    } else {
        [wgpu::Backends::VULKAN, wgpu::Backends::PRIMARY]
    };
    ways.into_iter().find_map(|backends| {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            flags: wgpu::InstanceFlags::empty(),
            ..Default::default()
        });
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: power(),
            force_fallback_adapter: no_chip(),
            ..Default::default()
        }))
    })
}
