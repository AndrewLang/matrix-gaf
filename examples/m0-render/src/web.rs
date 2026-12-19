use crate::renderer::GpuRenderer;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlCanvasElement;

thread_local! {
    static RESIZE_HANDLER: RefCell<Option<Closure<dyn FnMut()>>> = const { RefCell::new(None) };
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("window is unavailable"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("document is unavailable"))?;
    let canvas = document
        .get_element_by_id("matrix-gaf-canvas")
        .ok_or_else(|| JsValue::from_str("canvas #matrix-gaf-canvas was not found"))?
        .dyn_into::<HtmlCanvasElement>()?;

    spawn_local(async move {
        if let Err(error) = render_canvas(canvas).await {
            web_sys::console::error_1(&JsValue::from_str(&error));
            set_status(&format!("WGPU startup failed: {error}"));
        }
    });
    Ok(())
}

async fn render_canvas(canvas: HtmlCanvasElement) -> Result<(), String> {
    let instance = wgpu::Instance::default();
    let surface = instance
        .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
        .map_err(|error| format!("canvas surface creation failed: {error}"))?;
    let renderer = GpuRenderer::new(instance, surface, canvas.width(), canvas.height())
        .await
        .map_err(|error| error.to_string())?;
    let renderer = Rc::new(RefCell::new(renderer));
    draw_canvas(&canvas, &renderer)?;

    let resize_canvas = canvas.clone();
    let resize_renderer = Rc::clone(&renderer);
    let resize_handler = Closure::wrap(Box::new(move || {
        if let Err(error) = draw_canvas(&resize_canvas, &resize_renderer) {
            web_sys::console::error_1(&JsValue::from_str(&error));
            set_status(&format!("Resize failed: {error}"));
        }
    }) as Box<dyn FnMut()>);
    web_sys::window()
        .ok_or_else(|| "window is unavailable".to_owned())?
        .add_event_listener_with_callback("resize", resize_handler.as_ref().unchecked_ref())
        .map_err(|error| format!("could not register resize handler: {error:?}"))?;
    RESIZE_HANDLER.with(|handler| *handler.borrow_mut() = Some(resize_handler));
    set_status("Rendered on the WGPU canvas. Resize the page to reconfigure the surface.");
    Ok(())
}

fn draw_canvas(
    canvas: &HtmlCanvasElement,
    renderer: &Rc<RefCell<GpuRenderer>>,
) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "window is unavailable".to_owned())?;
    let scale = window.device_pixel_ratio();
    let width = ((canvas.client_width().max(1) as f64 * scale).round() as u32).max(1);
    let height = ((canvas.client_height().max(1) as f64 * scale).round() as u32).max(1);
    canvas.set_width(width);
    canvas.set_height(height);
    let mut renderer = renderer.borrow_mut();
    renderer
        .resize(width, height)
        .map_err(|error| error.to_string())?;
    renderer.render().map_err(|error| error.to_string())
}

fn set_status(message: &str) {
    if let Some(status) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("status"))
    {
        status.set_text_content(Some(message));
    }
}
