//! Windows Composition owns the scene. We upload only premultiplied foreground pixels.
use windows::{
    core::*,
    Foundation::{IPropertyValue, Numerics::Vector2, PropertyValue, Size},
    Graphics::{DirectX::*, Effects::*},
    System::DispatcherQueueController,
    Win32::{
        Foundation::{E_INVALIDARG, HMODULE, HWND, POINT},
        Graphics::{
            Direct2D::{Common::*, *},
            Direct3D::*,
            Direct3D11::*,
            Dxgi::{Common::*, IDXGIDevice},
        },
        System::WinRT::{Composition::*, Graphics::Direct2D::*, *},
    },
    UI::Composition::{Desktop::DesktopWindowTarget, *},
};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct Node {
    guid: GUID,
    input: IGraphicsEffectSource,
    props: Vec<IInspectable>,
}
impl IGraphicsEffectSource_Impl for Node_Impl {}
impl IGraphicsEffect_Impl for Node_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(HSTRING::new())
    }
    fn SetName(&self, _: &HSTRING) -> Result<()> {
        Ok(())
    }
}
impl IGraphicsEffectD2D1Interop_Impl for Node_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(self.guid)
    }
    fn GetNamedPropertyMapping(
        &self,
        _: &PCWSTR,
        _: *mut u32,
        _: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING,
    ) -> Result<()> {
        Err(E_INVALIDARG.into())
    }
    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(self.props.len() as _)
    }
    fn GetProperty(&self, i: u32) -> Result<IPropertyValue> {
        self.props.get(i as usize).ok_or(E_INVALIDARG)?.cast()
    }
    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
    fn GetSource(&self, i: u32) -> Result<IGraphicsEffectSource> {
        if i == 0 {
            Ok(self.input.clone())
        } else {
            Err(E_INVALIDARG.into())
        }
    }
}
pub struct Engine {
    c: Compositor,
    device: CompositionGraphicsDevice,
    _queue: DispatcherQueueController,
}
fn drain_action(action: Result<windows::Foundation::IAsyncAction>) {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let Ok(action) = action else { return };
    let limit = std::time::Instant::now() + std::time::Duration::from_secs(2);
    unsafe {
        let mut msg = std::mem::zeroed();
        while action.Status().is_ok_and(|v| v.0 == 0) && std::time::Instant::now() < limit {
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            MsgWaitForMultipleObjectsEx(0, std::ptr::null(), 10, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        // Commit all detached targets while the calling STA can still service callbacks.
        drain_action(self.c.RequestCommitAsync());
        let _ = self.c.Close();
        drain_action(self._queue.ShutdownQueueAsync());
    }
}
impl Engine {
    pub unsafe fn new() -> Result<Self> {
        let queue = CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: std::mem::size_of::<DispatcherQueueOptions>() as _,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?;
        let c = Compositor::new()?;
        let mut gpu = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut gpu),
            None,
            None,
        )?;
        let dx: IDXGIDevice = gpu.unwrap().cast()?;
        let dev = D2D1CreateDevice(&dx, None)?;
        let device = c.cast::<ICompositorInterop>()?.CreateGraphicsDevice(&dev)?;
        Ok(Self {
            c,
            device,
            _queue: queue,
        })
    }
    fn effect(&self, w: f32, h: f32, blur: f32, d: f32) -> Result<CompositionEffectBrush> {
        let src = CompositionEffectSourceParameter::Create(&HSTRING::from("Scene"))?;
        let mut effect: IGraphicsEffect = Node {
            guid: CLSID_D2D1GaussianBlur,
            input: src.cast()?,
            props: vec![
                PropertyValue::CreateSingle(blur)?,
                PropertyValue::CreateUInt32(1)?,
                PropertyValue::CreateUInt32(1)?,
            ],
        }
        .into();
        if d > 0.0 {
            let matrix = [1.0 + 2.0 * d / w, 0., 0., 1.0 + 2.0 * d / h, -d, -d];
            effect = Node {
                guid: CLSID_D2D12DAffineTransform,
                input: effect.cast()?,
                props: vec![
                    PropertyValue::CreateUInt32(1)?,
                    PropertyValue::CreateUInt32(1)?,
                    PropertyValue::CreateSingleArray(&matrix)?,
                    PropertyValue::CreateSingle(0.)?,
                ],
            }
            .into();
        }
        let brush = self.c.CreateEffectFactory(&effect)?.CreateBrush()?;
        brush.SetSourceParameter(&HSTRING::from("Scene"), &self.c.CreateHostBackdropBrush()?)?;
        Ok(brush)
    }
    pub unsafe fn pane(
        &self,
        hwnd: windows_sys::Win32::Foundation::HWND,
        key: [i32; 5],
    ) -> Result<Pane> {
        let [width, height, r, blur, lens] = key;
        let (w, h) = (width as f32, height as f32);
        HRESULT(DwmSetWindowAttribute(hwnd, 17, &1i32 as *const _ as _, 4)).ok()?;
        let target = self
            .c
            .cast::<ICompositorDesktopInterop>()?
            .CreateDesktopWindowTarget(HWND(hwnd), false)?;
        let c = &self.c;
        let root = c.CreateContainerVisual()?;
        root.SetSize(Vector2 { X: w, Y: h })?;
        target.SetRoot(&root)?;
        let layers = root.Children()?;
        let surf = self.device.CreateDrawingSurface(
            Size {
                Width: w,
                Height: h,
            },
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            DirectXAlphaMode::Premultiplied,
        )?;
        let rings = if lens > 0 { 4 } else { 0 };
        for i in 0..=rings {
            let u = i as f32 / rings.max(1) as f32;
            let inset = u * (w.min(h) * 0.22).min(5. + lens as f32 * 0.18);
            let d = lens as f32 * 0.32 * (1. - u).powf(2.4);
            let layer = c.CreateSpriteVisual()?;
            layer.SetSize(Vector2 { X: w, Y: h })?;
            let rect = c.CreateRoundedRectangleGeometry()?;
            let round = (r as f32 - inset).max(0.);
            rect.SetOffset(Vector2 { X: inset, Y: inset })?;
            rect.SetSize(Vector2 {
                X: w - inset * 2.,
                Y: h - inset * 2.,
            })?;
            rect.SetCornerRadius(Vector2 { X: round, Y: round })?;
            layer.SetClip(&c.CreateGeometricClipWithGeometry(&rect)?)?;
            layer.SetBrush(&self.effect(w, h, blur as f32 * 0.32, d)?)?;
            layers.InsertAtTop(&layer)?;
        }
        let ink = c.CreateSpriteVisual()?;
        ink.SetSize(Vector2 { X: w, Y: h })?;
        ink.SetBrush(&c.CreateSurfaceBrushWithSurface(&surf)?)?;
        layers.InsertAtTop(&ink)?;
        Ok(Pane {
            target,
            surf,
            bmp: None,
            key,
        })
    }
}
pub struct Pane {
    target: DesktopWindowTarget,
    surf: CompositionDrawingSurface,
    bmp: Option<ID2D1Bitmap1>,
    pub key: [i32; 5],
}
impl Drop for Pane {
    fn drop(&mut self) {
        let _ = self.target.Close();
    }
}
impl Pane {
    pub unsafe fn update(&mut self, pixels: &[u32]) -> Result<()> {
        let draw = self.surf.cast::<ICompositionDrawingSurfaceInterop>()?;
        let mut pt = POINT::default();
        let w = self.key[0] as u32;
        let h = self.key[1] as u32;
        if pixels.len() != (w * h) as usize {
            return Err(E_INVALIDARG.into());
        }
        let ctx: ID2D1DeviceContext = draw.BeginDraw(None, &mut pt)?;
        let done = (|| -> Result<()> {
            if let Some(b) = &self.bmp {
                b.CopyFromMemory(None, pixels.as_ptr().cast(), 4 * w)?
            } else {
                self.bmp = Some(ctx.CreateBitmap(
                    D2D_SIZE_U {
                        width: w,
                        height: h,
                    },
                    Some(pixels.as_ptr().cast()),
                    4 * w,
                    &D2D1_BITMAP_PROPERTIES1 {
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                        },
                        dpiX: 96.,
                        dpiY: 96.,
                        ..Default::default()
                    },
                )?)
            }
            ctx.SetUnitMode(D2D1_UNIT_MODE_PIXELS);
            ctx.DrawImage(
                self.bmp.as_ref().unwrap(),
                Some(&D2D_POINT_2F {
                    x: pt.x as f32,
                    y: pt.y as f32,
                }),
                None,
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                D2D1_COMPOSITE_MODE_SOURCE_COPY,
            );
            Ok(())
        })();
        draw.EndDraw()?;
        done
    }
}
