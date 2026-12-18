use std::{
    fs,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Mutex,
    },
    time::Duration,
};
use tauri::{
    webview::PageLoadEvent, AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
use webview2_com::{
    Microsoft::Web::WebView2::Win32::{ICoreWebView2Environment6, ICoreWebView2_7},
    PrintToPdfCompletedHandler,
};
use windows_core::{Interface, HSTRING};

type Signal = mpsc::Sender<Result<(), String>>;
static NEXT: AtomicU64 = AtomicU64::new(1);
const TIMEOUT: Duration = Duration::from_secs(45);

#[derive(Default)]
pub struct Pending(Mutex<Option<(u64, Signal)>>);

#[tauri::command]
pub fn page_ready(
    window: WebviewWindow,
    pending: tauri::State<Pending>,
    nonce: u64,
    error: Option<String>,
) {
    if !window.label().starts_with("printer-") {
        return;
    }
    if let Ok(mut slot) = pending.0.lock() {
        if slot.as_ref().is_some_and(|(n, _)| *n == nonce) {
            if let Some((_, sender)) = slot.take() {
                let _ = sender.send(error.map_or(Ok(()), Err));
            }
        }
    }
}

pub struct Printer {
    window: WebviewWindow,
    dir: tempfile::TempDir,
}

impl Drop for Printer {
    fn drop(&mut self) {
        if let Ok(mut slot) = self.window.state::<Pending>().0.lock() {
            *slot = None;
        }
        let _ = self.window.destroy();
    }
}

impl Printer {
    // Run on a background worker. The main thread must stay free for WebView2 callbacks.
    pub fn new(app: &AppHandle) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        let label = format!("printer-{}", NEXT.fetch_add(1, Ordering::Relaxed));
        let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App("print.html".into()))
            .visible(false)
            .skip_taskbar(true)
            .focused(false)
            .inner_size(794., 1123.)
            .on_page_load(move |_, payload| {
                if matches!(payload.event(), PageLoadEvent::Finished) {
                    let _ = tx.send(());
                }
            })
            .build()
            .map_err(|e| e.to_string())?;
        let printer = Self { window, dir };
        rx.recv_timeout(TIMEOUT)
            .map_err(|_| "Không khởi tạo được WebView2 để in.".to_string())?;
        Ok(printer)
    }

    pub fn pdf(&self, html: &str) -> Result<Vec<u8>, String> {
        let nonce = NEXT.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel();
        *self
            .window
            .state::<Pending>()
            .0
            .lock()
            .map_err(|e| e.to_string())? = Some((nonce, tx));
        let encoded = serde_json::to_string(html).map_err(|e| e.to_string())?;
        self.window
            .eval(format!("window.renderPayslip({encoded},{nonce})"))
            .map_err(|e| e.to_string())?;
        rx.recv_timeout(TIMEOUT)
            .map_err(|_| "Hết thời gian chờ hiển thị phiếu.")??;
        let path = self.dir.path().join(format!("{nonce}.pdf"));
        let target = HSTRING::from(path.as_os_str());
        let (tx, rx) = mpsc::channel();
        self.window
            .with_webview(move |view| {
                let done = tx.clone();
                let handler =
                    PrintToPdfCompletedHandler::create(Box::new(move |result, success| {
                        let status = result.map_err(|e| e.to_string()).and_then(|_| {
                            if success {
                                Ok(())
                            } else {
                                Err("Không in được PDF.".to_string())
                            }
                        });
                        let _ = done.send(status);
                        Ok(())
                    }));
                // COM controller and environment are accessed only on the WebView thread.
                let print = || -> windows_core::Result<()> {
                    unsafe {
                        let web: ICoreWebView2_7 = view.controller().CoreWebView2()?.cast()?;
                        let env: ICoreWebView2Environment6 = view.environment().cast()?;
                        let settings = env.CreatePrintSettings()?;
                        settings.SetPageWidth(210. / 25.4)?;
                        settings.SetPageHeight(297. / 25.4)?;
                        settings.SetMarginTop(0.)?;
                        settings.SetMarginBottom(0.)?;
                        settings.SetMarginLeft(0.)?;
                        settings.SetMarginRight(0.)?;
                        settings.SetShouldPrintBackgrounds(true)?;
                        settings.SetShouldPrintHeaderAndFooter(false)?;
                        web.PrintToPdf(&target, &settings, &handler)
                    }
                };
                if let Err(e) = print() {
                    let _ = tx.send(Err(e.to_string()));
                }
            })
            .map_err(|e| e.to_string())?;
        rx.recv_timeout(TIMEOUT)
            .map_err(|_| "WebView2 không trả kết quả in PDF.")??;
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&path);
        if !bytes.starts_with(b"%PDF-") {
            return Err("WebView2 trả về tệp PDF không hợp lệ.".into());
        }
        Ok(bytes)
    }
}
