use include_dir::{Dir, include_dir};
use ramzes::{CREDIT, Config, Control, NAMES, Report, TITLE, platform, reports, threads};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io,
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use wry::{WebContext, WebViewBuilder, http::Response};
static FRONTEND: Dir = include_dir!("$CARGO_MANIFEST_DIR/frontend/dist");

#[derive(Deserialize)]
struct Request {
    id: u64,
    method: String,
    args: Vec<Value>,
}
enum Message {
    Call(Request),
    Modules(u64, Result<Value, String>),
}
#[derive(Default)]
struct App {
    report: Arc<Mutex<Report>>,
    task: Option<(Arc<Control>, thread::JoinHandle<()>)>,
}
impl App {
    fn stop(&self) {
        if let Some((c, _)) = &self.task {
            c.stop()
        }
    }
    fn join(&mut self) {
        if let Some((_, handle)) = self.task.take() {
            let _ = handle.join();
        }
    }
    fn start(&mut self, cfg: Config) -> Result<(), String> {
        if self.task.as_ref().is_some_and(|(_, h)| !h.is_finished()) {
            return Err("busy".into());
        }
        self.join();
        let report = self.report.clone();
        let c = Arc::new(Control::default());
        let control = c.clone();
        *report.lock().unwrap() = Report {
            config: cfg.clone(),
            status: "running".into(),
            started: chrono::Utc::now(),
            ..Default::default()
        };
        let task = thread::spawn(move || {
            let mut r = reports::run_with_checkpoints(cfg, &control, |r| {
                *report.lock().unwrap() = r.clone()
            });
            if let Err(e) = reports::save(&r) {
                r.message.push_str(&format!(" • History: {e}"))
            }
            *report.lock().unwrap() = r;
        });
        self.task = Some((c, task));
        Ok(())
    }
    fn call(&mut self, req: Request) -> Result<Value, Box<dyn std::error::Error>> {
        let arg = |i: usize| {
            req.args
                .get(i)
                .and_then(Value::as_str)
                .ok_or("missing argument")
        };
        Ok(match req.method.as_str() {
            "State" => {
                let mut r = self.report.lock().unwrap().clone();
                if r.status == "running" {
                    r.seconds =
                        (chrono::Utc::now() - r.started).num_milliseconds().max(0) as f64 / 1000.;
                }
                json!({"Version":concat!("v",env!("CARGO_PKG_VERSION")),"Credit":CREDIT,"Memory":platform::memory()?,"Report":r,"MaxThreads":threads(),"Names":NAMES})
            }
            "Start" => {
                self.start(serde_json::from_value(
                    req.args.first().ok_or("missing config")?.clone(),
                )?)?;
                Value::Null
            }
            "Stop" => {
                self.stop();
                Value::Null
            }
            "History" => json!(reports::list()?),
            "Load" => json!(reports::load(arg(0)?)?),
            "Export" => export(arg(0)?, arg(1)?)?,
            "Open" => {
                let url = arg(0)?;
                if !matches!(
                    url,
                    "https://t.me/Olgardd" | "mailto:KosenkoOleg.dev@gmail.com"
                ) {
                    return Err("invalid contact".into());
                }
                let wide: Vec<_> = url.encode_utf16().chain([0]).collect();
                let result = unsafe {
                    windows_sys::Win32::UI::Shell::ShellExecuteW(
                        std::ptr::null_mut(),
                        windows_sys::w!("open"),
                        wide.as_ptr(),
                        std::ptr::null(),
                        std::ptr::null(),
                        1,
                    )
                };
                if result as isize <= 32 {
                    return Err("cannot open contact".into());
                }
                Value::Null
            }
            _ => return Err("unknown request".into()),
        })
    }
}
fn export(id: &str, format: &str) -> io::Result<Value> {
    let r = reports::load(id)?;
    let (ext, bytes) = match format {
        "json" => ("json", serde_json::to_vec_pretty(&r)?),
        "csv" => ("csv", reports::csv(&r)?),
        "txt-ru" | "txt-en" => ("txt", reports::text(&r, format == "txt-ru").into_bytes()),
        _ => return Err(io::Error::other("invalid format")),
    };
    let choice = rfd::FileDialog::new()
        .add_filter(ext, &[ext])
        .set_file_name(format!(
            "RAMzes-{}.{ext}",
            r.started.format("%Y%m%d-%H%M%S")
        ))
        .save_file();
    if let Some(path) = choice {
        std::fs::write(&path, bytes)?;
        Ok(json!(path))
    } else {
        Ok(json!(""))
    }
}
pub fn start() -> Result<(), Box<dyn std::error::Error>> {
    let events = EventLoopBuilder::<Message>::with_user_event().build();
    let ipc = events.create_proxy();
    let proxy = events.create_proxy();
    let window = WindowBuilder::new()
        .with_title(TITLE)
        .with_inner_size(LogicalSize::new(1180, 790))
        .with_min_inner_size(LogicalSize::new(960, 660))
        .build(&events)?;
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("missing LOCALAPPDATA")?)
        .join("RAMzes/WebView2");
    let mut context = WebContext::new(Some(dir));
    let view = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("ramzes".into(), |_, request| asset(request.uri().path()))
        .with_navigation_handler(|s| local_page(&s))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_initialization_script(include_str!("bridge.js"))
        .with_ipc_handler(move |req| {
            if local_page(&req.uri().to_string())
                && let Ok(r) = serde_json::from_str(req.body())
            {
                let _ = ipc.send_event(Message::Call(r));
            }
        })
        .with_url("ramzes://localhost/")
        .build(&window)?;

    let mut app = App::default();
    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let _keep_window_alive = &window;
        let reply = |id: u64, res: Result<Value, String>| {
            let ok = res.is_ok();
            let value = res.unwrap_or_else(Value::String);
            let _ = view.evaluate_script(&format!("window.ramzesReply({id},{ok},{value});"));
        };
        match event {
            Event::UserEvent(Message::Call(req)) if req.method == "Modules" => {
                let notify = proxy.clone();
                thread::spawn(move || {
                    let _ = notify.send_event(Message::Modules(req.id, platform::modules()));
                });
            }
            Event::UserEvent(Message::Call(req)) => {
                reply(req.id, app.call(req).map_err(|e| e.to_string()))
            }
            Event::UserEvent(Message::Modules(id, res)) => reply(id, res),
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                app.stop();
                app.join();
                *flow = ControlFlow::Exit;
            }
            _ => (),
        }
    })
}

fn local_page(url: &str) -> bool {
    matches!(
        url.trim_end_matches('/'),
        "ramzes://localhost" | "http://ramzes.localhost" | "https://ramzes.localhost"
    )
}
fn asset(path: &str) -> Response<std::borrow::Cow<'static, [u8]>> {
    let path = path.trim_start_matches('/');
    let name = if path.is_empty() { "index.html" } else { path };
    let mime = match name.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    };
    let file = FRONTEND.get_file(name);
    let policy = concat!(
        "default-src 'self'; style-src 'self' 'unsafe-inline'; ",
        "img-src 'self' data:; object-src 'none'; frame-src 'none'; base-uri 'none'"
    );
    Response::builder()
        .status(if file.is_some() { 200 } else { 404 })
        .header("Content-Type", mime)
        .header("Content-Security-Policy", policy)
        .body(file.map_or(&[][..], |f| f.contents()).into())
        .unwrap()
}
