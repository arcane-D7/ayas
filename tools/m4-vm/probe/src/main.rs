use wgpu::{Backends, Instance, InstanceDescriptor, PowerPreference, RequestAdapterOptions};

fn main() {
    pollster::block_on(async {
        let mut descriptor = InstanceDescriptor::new_without_display_handle();
        descriptor.backends = Backends::VULKAN | Backends::GL;
        let instance = Instance::new(descriptor);
        for force_fallback_adapter in [false, true] {
            let options = RequestAdapterOptions {
                power_preference: PowerPreference::LowPower,
                compatible_surface: None,
                force_fallback_adapter,
                ..Default::default()
            };
            println!("request force_fallback_adapter={force_fallback_adapter}");
            match instance.request_adapter(&options).await {
                Ok(adapter) => {
                    println!("adapter: {:?}", adapter.get_info());
                    println!("features: {:?}", adapter.features());
                    match adapter.request_device(&Default::default()).await {
                        Ok((_device, _queue)) => println!("device+queue: created"),
                        Err(error) => println!("device request error: {error}"),
                    }
                }
                Err(error) => println!("adapter request error: {error}"),
            }
        }
    });
}
