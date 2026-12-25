use super::{CaptureStats, CapturedFrame};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, RwLock,
};

#[cfg(target_os = "windows")]
pub fn spawn_capture_thread(
    latest: Arc<RwLock<Option<CapturedFrame>>>,
    running: Arc<AtomicBool>,
    stats: Arc<RwLock<CaptureStats>>,
    target_fps: u32,
) {
    use image::{codecs::jpeg::JpegEncoder, ExtendedColorType, ImageEncoder};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use windows::core::Interface;
    use windows::Win32::Foundation::HMODULE;
    use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0};
    use windows::Win32::Graphics::Direct3D11::{
        D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Resource, ID3D11Texture2D,
        D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAPPED_SUBRESOURCE,
        D3D11_MAP_READ, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, IDXGIOutput1, IDXGIResource, DXGI_ERROR_WAIT_TIMEOUT,
        DXGI_OUTDUPL_FRAME_INFO,
    };

    std::thread::Builder::new()
        .name("berafall-dxgi-60fps".to_string())
        .spawn(move || {
            let init_res = (|| -> windows::core::Result<_> {
                unsafe {
                    let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
                    let adapter = factory.EnumAdapters1(0)?;
                    let output = adapter.EnumOutputs(0)?;
                    let output1: IDXGIOutput1 = output.cast()?;

                    let mut device: Option<ID3D11Device> = None;
                    let mut context: Option<ID3D11DeviceContext> = None;
                    let feature_levels = [D3D_FEATURE_LEVEL_11_0];
                    D3D11CreateDevice(
                        &adapter,
                        D3D_DRIVER_TYPE_HARDWARE,
                        HMODULE::default(),
                        D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                        Some(&feature_levels),
                        D3D11_SDK_VERSION,
                        Some(&mut device),
                        None,
                        Some(&mut context),
                    )?;
                    let device = device.unwrap();
                    let context = context.unwrap();
                    let dupl = output1.DuplicateOutput(&device)?;
                    Ok((device, context, dupl))
                }
            })();

            let (device, context, dupl) = match init_res {
                Ok(v) => v,
                Err(_) => {
                    running.store(false, Ordering::SeqCst);
                    if let Ok(mut st) = stats.write() {
                        st.running = false;
                        st.backend = "DXGI init unavailable (retry in Settings)";
                    }
                    return;
                }
            };

            let frame_budget = Duration::from_millis((1000 / target_fps.max(1)) as u64);
            let mut staging: Option<ID3D11Texture2D> = None;
            let mut last_hash: u64 = 0;
            let mut seq: u64 = 0;
            let mut fps_window_start = Instant::now();
            let mut fps_count: u64 = 0;

            if let Ok(mut st) = stats.write() {
                st.running = true;
                st.target_fps = target_fps;
                st.backend = "DXGI Desktop Duplication";
            }

            while running.load(Ordering::Relaxed) {
                let tick = Instant::now();
                unsafe {
                    let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
                    let mut resource: Option<IDXGIResource> = None;
                    let hr = dupl.AcquireNextFrame(16, &mut info, &mut resource);
                    if hr.is_err() {
                        if hr.err().map(|e| e.code()) == Some(DXGI_ERROR_WAIT_TIMEOUT) {
                            continue;
                        }
                        std::thread::sleep(Duration::from_millis(50));
                        continue;
                    }

                    if let Some(res) = resource {
                        if let Ok(tex) = res.cast::<ID3D11Texture2D>() {
                            let mut desc = D3D11_TEXTURE2D_DESC::default();
                            tex.GetDesc(&mut desc);

                            let needs_staging = staging.as_ref().map_or(true, |s| {
                                let mut sdesc = D3D11_TEXTURE2D_DESC::default();
                                s.GetDesc(&mut sdesc);
                                sdesc.Width != desc.Width || sdesc.Height != desc.Height
                            });
                            if needs_staging {
                                let sdesc = D3D11_TEXTURE2D_DESC {
                                    Width: desc.Width,
                                    Height: desc.Height,
                                    MipLevels: 1,
                                    ArraySize: 1,
                                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                                    SampleDesc: desc.SampleDesc,
                                    Usage: D3D11_USAGE_STAGING,
                                    BindFlags: 0,
                                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                                    MiscFlags: 0,
                                };
                                let mut new_tex: Option<ID3D11Texture2D> = None;
                                if device.CreateTexture2D(&sdesc, None, Some(&mut new_tex)).is_ok() {
                                    staging = new_tex;
                                }
                            }

                            if let Some(stg) = &staging {
                                let dst_res: ID3D11Resource = stg.cast().unwrap();
                                let src_res: ID3D11Resource = tex.cast().unwrap();
                                context.CopyResource(&dst_res, &src_res);

                                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                                if context.Map(&dst_res, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).is_ok() {
                                    let w = desc.Width as usize;
                                    let h = desc.Height as usize;
                                    let pitch = mapped.RowPitch as usize;
                                    let ptr = mapped.pData as *const u8;

                                    // Fast 8x8 luma hash to avoid redundant CPU JPEG encodes on static screens.
                                    let mut hash: u64 = 0xcbf29ce484222325;
                                    for gy in 0..8 {
                                        let y = (gy * h) / 8;
                                        for gx in 0..8 {
                                            let x = (gx * w) / 8;
                                            let off = y * pitch + x * 4;
                                            let b = *ptr.add(off) as u64;
                                            let g = *ptr.add(off + 1) as u64;
                                            let r = *ptr.add(off + 2) as u64;
                                            let luma = (r * 3 + g * 6 + b) / 10;
                                            hash ^= luma >> 3;
                                            hash = hash.wrapping_mul(0x100000001b3);
                                        }
                                    }

                                    seq += 1;
                                    fps_count += 1;

                                    // Downscale by 2x into RGB and JPEG encode only when frame content changes (or first frame).
                                    if seq == 1 || hash != last_hash {
                                        last_hash = hash;
                                        let dw = (w / 2).max(1);
                                        let dh = (h / 2).max(1);
                                        let mut rgb = Vec::with_capacity(dw * dh * 3);
                                        for y in 0..dh {
                                            let sy = y * 2;
                                            for x in 0..dw {
                                                let sx = x * 2;
                                                let off = sy * pitch + sx * 4;
                                                rgb.push(*ptr.add(off + 2)); // R
                                                rgb.push(*ptr.add(off + 1)); // G
                                                rgb.push(*ptr.add(off));     // B
                                            }
                                        }
                                        let mut jpeg_bytes = Vec::new();
                                        let enc = JpegEncoder::new_with_quality(&mut jpeg_bytes, 78);
                                        if enc.write_image(&rgb, dw as u32, dh as u32, ExtendedColorType::Rgb8).is_ok() {
                                            let ts = SystemTime::now()
                                                .duration_since(UNIX_EPOCH)
                                                .map(|d| d.as_millis() as u64)
                                                .unwrap_or(0);
                                            if let Ok(mut slot) = latest.write() {
                                                *slot = Some(CapturedFrame {
                                                    width: desc.Width,
                                                    height: desc.Height,
                                                    jpeg_bytes,
                                                    luma_hash: hash,
                                                    seq,
                                                    timestamp_ms: ts,
                                                });
                                            }
                                        }
                                    }
                                    context.Unmap(&dst_res, 0);

                                    let elapsed_win = fps_window_start.elapsed().as_secs_f32();
                                    if elapsed_win >= 1.0 {
                                        let measured = fps_count as f32 / elapsed_win;
                                        fps_count = 0;
                                        fps_window_start = Instant::now();
                                        if let Ok(mut st) = stats.write() {
                                            st.width = desc.Width;
                                            st.height = desc.Height;
                                            st.measured_fps = (measured * 10.0).round() / 10.0;
                                            st.frames_captured = seq;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let _ = dupl.ReleaseFrame();
                }

                let spent = tick.elapsed();
                if spent < frame_budget {
                    std::thread::sleep(frame_budget - spent);
                }
            }

            if let Ok(mut st) = stats.write() {
                st.running = false;
                st.measured_fps = 0.0;
            }
        })
        .ok();
}

#[cfg(not(target_os = "windows"))]
pub fn spawn_capture_thread(
    _latest: Arc<RwLock<Option<CapturedFrame>>>,
    running: Arc<AtomicBool>,
    stats: Arc<RwLock<CaptureStats>>,
    _target_fps: u32,
) {
    running.store(false, Ordering::SeqCst);
    if let Ok(mut st) = stats.write() {
        st.running = false;
        st.backend = "Non-Windows stub (DXGI runs on Windows 10/11)";
    }
}
