use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Unknown,
}

impl GpuVendor {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            GpuVendor::Nvidia => "NVIDIA",
            GpuVendor::Amd => "AMD",
            GpuVendor::Intel => "Intel",
            GpuVendor::Unknown => "No detectada",
        }
    }
}

/// Detecta el fabricante de GPU principal usando DXGI, ignorando adaptadores por software.
/// Prioridad: NVIDIA (0x10DE) > AMD (0x1002) > Intel (0x8086).
pub fn detect_gpu() -> GpuVendor {
    let factory: IDXGIFactory1 = match unsafe { CreateDXGIFactory1() } {
        Ok(f) => f,
        Err(e) => {
            log::warn!("No se pudo crear IDXGIFactory1 para detectar GPU: {e}");
            return GpuVendor::Unknown;
        }
    };

    let mut found_nvidia = false;
    let mut found_amd = false;
    let mut found_intel = false;

    let mut index = 0u32;
    loop {
        let adapter = match unsafe { factory.EnumAdapters1(index) } {
            Ok(a) => a,
            Err(_) => break,
        };
        index += 1;

        let desc = match unsafe { adapter.GetDesc1() } {
            Ok(d) => d,
            Err(_) => continue,
        };

        if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
            continue;
        }

        match desc.VendorId {
            0x10DE => found_nvidia = true,
            0x1002 => found_amd = true,
            0x8086 => found_intel = true,
            _ => {}
        }
    }

    let vendor = if found_nvidia {
        GpuVendor::Nvidia
    } else if found_amd {
        GpuVendor::Amd
    } else if found_intel {
        GpuVendor::Intel
    } else {
        GpuVendor::Unknown
    };

    log::info!("GPU detectada: {:?}", vendor);
    vendor
}
