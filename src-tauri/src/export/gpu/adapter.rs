// A trial can be told to keep off the card while somebody else needs it.
#[cfg(test)]
pub fn small_chip() -> bool {
    std::env::var_os("TCURSOR_SMALL_CHIP").is_some()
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
    [wgpu::Backends::VULKAN, wgpu::Backends::PRIMARY]
        .into_iter()
        .find_map(|backends| {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends,
                flags: wgpu::InstanceFlags::empty(),
                ..Default::default()
            });
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: power(),
                ..Default::default()
            }))
        })
}
