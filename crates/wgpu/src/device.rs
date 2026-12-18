use web_sys::HtmlCanvasElement;
use crate::WgpuSurface;

pub struct WgpuDevice {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub format: wgpu::TextureFormat,
}

impl WgpuDevice {
    pub async fn new() -> Result<Self, String> {
        let instance = wgpu::Instance::default();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .ok_or_else(|| "No WebGPU adapter found".to_string())?;

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default(), None)
            .await
            .map_err(|e| format!("Device error: {e:?}"))?;

        let format = wgpu::TextureFormat::Bgra8Unorm;

        Ok(Self {
            instance,
            adapter,
            device,
            queue,
            format,
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn create_surface(&self, _canvas: HtmlCanvasElement) -> Result<WgpuSurface, String> {
        Err("Canvas surfaces are only supported on wasm32".to_string())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn create_surface(&self, canvas: HtmlCanvasElement) -> Result<WgpuSurface, String> {
        let width = canvas.width().max(1);
        let height = canvas.height().max(1);

        let surface = self
            .instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
            .map_err(|e| format!("Surface error: {e:?}"))?;

        let caps = surface.get_capabilities(&self.adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .unwrap_or(self.format);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&self.device, &config);

        Ok(WgpuSurface { surface, config })
    }
}
