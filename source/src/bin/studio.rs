#![windows_subsystem = "windows"]
// The host owns native dialogs, files and window management. The WebView gets
// only embedded UI code, PDF metadata and a reduced PNG for the current page.
#[path = "../dialog.rs"]
mod dialog;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    env, fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{HiDpi::*, Input::KeyboardAndMouse::ReleaseCapture, WindowsAndMessaging::*},
    },
    core::{HSTRING, Interface, PCWSTR, PWSTR, w},
};

thread_local! {
    static HOST:RefCell<Option<ICoreWebView2Controller>>= const {RefCell::new(None)};
    static RUNNING:Cell<bool> = const {Cell::new(false)};
}
fn sync_bounds(hwnd: HWND) {
    let host = HOST.with_borrow(Clone::clone);
    if let Some(host) = host {
        unsafe {
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let _ = host.SetBounds(rect);
            let _ = host.NotifyParentWindowPositionChanged();
        }
    }
}

extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_NCCALCSIZE if wp.0 != 0 => {
                // Retain sizing edges and the Windows shadow, replace the caption.
                let area = &mut *(lp.0 as *mut NCCALCSIZE_PARAMS);
                let top = area.rgrc[0].top;
                let _ = DefWindowProcW(hwnd, msg, wp, lp);
                let dpi = GetDpiForWindow(hwnd);
                let inset = GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi)
                    + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
                area.rgrc[0].top = top + if IsZoomed(hwnd).as_bool() { inset } else { 1 };
                return LRESULT(0);
            }
            WM_GETMINMAXINFO => {
                let info = &mut *(lp.0 as *mut MINMAXINFO);
                let dpi = GetDpiForWindow(hwnd) as i32;
                info.ptMinTrackSize = POINT {
                    x: 820 * dpi / 96,
                    y: 510 * dpi / 96,
                };
                return LRESULT(0);
            }
            WM_DPICHANGED => {
                let r = *(lp.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                sync_bounds(hwnd);
                return LRESULT(0);
            }
            WM_SIZE | WM_MOVE => {
                sync_bounds(hwnd);
            }
            WM_CLOSE => {
                if RUNNING.get()
                    && MessageBoxW(
                        Some(hwnd),
                        w!(
                            "Stop the export and close PDF2Alpha? Completed PNGs will stay in their folders."
                        ),
                        w!("Export in progress"),
                        MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION,
                    ) != IDYES
                {
                    return LRESULT(0);
                }
                close_window(hwnd);
                return LRESULT(0);
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}

fn close_window(hwnd: HWND) {
    if let Some(c) = HOST.take() {
        unsafe {
            let _ = c.Close();
        }
    }
    unsafe {
        let _ = DestroyWindow(hwnd);
    }
}

fn window() -> Result<HWND> {
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = w!("PDF2AlphaWorkspace");
        let wc = WNDCLASSW {
            hInstance: instance,
            lpfnWndProc: Some(proc),
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hIcon: LoadIconW(Some(instance), PCWSTR(std::ptr::without_provenance(1)))
                .unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let mut r = RECT::default();
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&mut r as *mut RECT).cast()),
            Default::default(),
        )?;
        let dpi = GetDpiForSystem() as i32;
        let w = (1184 * dpi / 96).min(r.right - r.left - 24);
        let h = (792 * dpi / 96).min(r.bottom - r.top - 20);
        Ok(CreateWindowExW(
            Default::default(),
            class,
            w!("PDF2Alpha"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            (r.right + r.left - w) / 2,
            (r.bottom + r.top - h) / 2,
            w,
            h,
            None,
            None,
            Some(instance),
            None,
        )?)
    }
}

fn webview(hwnd: HWND, profile: &Path) -> Result<ICoreWebView2Controller> {
    let (tx, rx) = mpsc::channel();
    let dir = HSTRING::from(profile.as_os_str());
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &dir, None, &handler)
                .map_err(Into::into)
        }),
        Box::new(move |err, environment| {
            err?;
            let _ = tx.send(environment);
            Ok(())
        }),
    )
    .context("Cannot start Microsoft Edge WebView2. Check the installed WebView2 Runtime.")?;
    let env = rx.recv()?.context("WebView2 did not start")?;
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            env.CreateCoreWebView2Controller(hwnd, &handler)
                .map_err(Into::into)
        }),
        Box::new(move |err, controller| {
            err?;
            let _ = tx.send(controller);
            Ok(())
        }),
    )?;
    rx.recv()?.context("Cannot create workspace")
}

fn dropped(event: &ICoreWebView2WebMessageReceivedEventArgs) -> Result<Vec<String>> {
    let mut list = vec![];
    unsafe {
        let items = event
            .cast::<ICoreWebView2WebMessageReceivedEventArgs2>()?
            .AdditionalObjects()?;
        let mut len = 0;
        items.Count(&mut len)?;
        for i in 0..len {
            let file = items.GetValueAtIndex(i)?.cast::<ICoreWebView2File>()?;
            let mut path = PWSTR::null();
            file.Path(&mut path)?;
            list.push(take_pwstr(path));
        }
    }
    Ok(list)
}

fn send(view: &ICoreWebView2, data: Value) {
    unsafe {
        let _ = view.PostWebMessageAsJson(&HSTRING::from(data.to_string()));
    }
}

fn setup(view: &ICoreWebView2, hwnd: HWND, commands: mpsc::Sender<Value>) -> Result<()> {
    unsafe {
        let settings = view.Settings()?;
        settings.SetIsStatusBarEnabled(false)?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        settings.SetAreDevToolsEnabled(false)?;
        settings.SetIsZoomControlEnabled(false)?;
        settings
            .cast::<ICoreWebView2Settings3>()?
            .SetAreBrowserAcceleratorKeysEnabled(false)?;
        let mut token = 0;
        if let Ok(regions) = settings.cast::<ICoreWebView2Settings9>() {
            let _ = regions.SetIsNonClientRegionSupportEnabled(true);
        }
        // Only the initial, host-supplied NavigateToString is permitted.
        let first_document = Cell::new(true);
        view.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, event| {
                if let Some(event) = event
                    && !first_document.replace(false)
                {
                    event.SetCancel(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        view.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(e) = args {
                    e.SetHandled(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        view.add_WebMessageReceived(&WebMessageReceivedEventHandler::create(Box::new(move |_,event|{
            if let Some(e)=event {
                let mut raw=PWSTR::null();
                e.WebMessageAsJson(&mut raw)?;
                if let Ok(mut req)=serde_json::from_str::<Value>(&take_pwstr(raw)){
                    if req["type"]=="drop" {
                        req=match dropped(&e){
                            Ok(files)=>json!({"type":"add","files":files}),
                            Err(_)=>json!({"type":"notice","message":"Couldn’t read the drop. Use Browse files instead."})
                        }
                    }
                    let _=commands.send(req);
                    let _=PostMessageW(Some(hwnd),WM_APP,WPARAM(0),LPARAM(0));
                }
            }
            Ok(())
        })),&mut token)?;
        let html = include_str!("../../ui/index.html")
            .replace("{{style}}", include_str!("../../ui/style.css"))
            .replace("{{logo}}", include_str!("../../ui/logo.svg"))
            .replace("{{art}}", include_str!("../../ui/art.svg"))
            .replace("{{script}}", include_str!("../../ui/app.js"));
        view.NavigateToString(&HSTRING::from(html))?;
    }
    Ok(())
}

fn run() -> Result<()> {
    let appdata =
        PathBuf::from(env::var_os("LOCALAPPDATA").context("Local application data unavailable")?)
            .join("PDF2Alpha");
    fs::create_dir_all(&appdata)?;
    let pref = appdata.join("preferences.json");
    let sample = env::current_exe()?
        .with_file_name("engine")
        .join("Alpine Prints.pdf");
    let hwnd = window()?;
    // Force non-client recalculation before sizing WebView2 on the first launch.
    unsafe {
        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )?;
    }
    let controller = webview(hwnd, &appdata.join("WebView"))?;
    let view = unsafe { controller.CoreWebView2()? };
    HOST.set(Some(controller.clone()));
    sync_bounds(hwnd);
    let (commands, requests) = mpsc::channel::<Value>();
    setup(&view, hwnd, commands)?;
    let cancelled = Arc::new(AtomicBool::new(false));
    let (jobs, queue) = mpsc::channel::<Value>();
    let (events, results) = mpsc::channel::<Value>();
    let event_window = hwnd.0 as isize;
    let worker_cancel = cancelled.clone();
    let worker = thread::spawn(move || {
        let notify = |result: Value| {
            let _ = events.send(result);
            unsafe {
                let _ = PostMessageW(Some(HWND(event_window as _)), WM_APP, WPARAM(0), LPARAM(0));
            }
        };
        let engine = pdf2alpha::load_pdfium();
        for req in queue {
            match &engine {
                Ok(pdfium) => pdf2alpha::jobs::process(pdfium, req, &worker_cancel, &notify),
                Err(e) => notify(
                    json!({"type":"error","action":req["type"],"token":req["token"],"path":req["path"],"message":format!("{e:#}")}),
                ),
            }
        }
    });
    let mut msg = MSG::default();
    let mut started = false;
    unsafe {
        controller.SetIsVisible(true)?;
        let timer = SetTimer(Some(hwnd), 42, 18000, None);
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
            if !started && msg.message == WM_TIMER && msg.hwnd == hwnd && msg.wParam.0 == timer {
                close_window(hwnd);
                anyhow::bail!(
                    "The workspace could not start. Check Microsoft Edge WebView2 Runtime, then reopen PDF2Alpha."
                );
            }
            if msg.message != WM_APP {
                continue;
            }
            for req in requests.try_iter() {
                let action = req["type"].as_str().unwrap_or("");
                match action {
                    "ready" => {
                        started = true;
                        let _ = KillTimer(Some(hwnd), timer);
                        let prefs = fs::read(&pref)
                            .ok()
                            .and_then(|v| serde_json::from_slice::<Value>(&v).ok());
                        let files: Vec<_> = env::args_os()
                            .skip(1)
                            .filter_map(|p| std::path::absolute(p).ok())
                            .collect();
                        send(
                            &view,
                            json!({"type":"ready","prefs":prefs,"files":files,"sample":sample}),
                        );
                        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                        let _ = controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                    }
                    "min" => {
                        let _ = ShowWindow(hwnd, SW_MINIMIZE);
                    }
                    "max" => {
                        let _ = ShowWindow(
                            hwnd,
                            if IsZoomed(hwnd).as_bool() {
                                SW_RESTORE
                            } else {
                                SW_MAXIMIZE
                            },
                        );
                    }
                    "close" => {
                        let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                    "drag" => {
                        if left_button_down() {
                            let _ = ReleaseCapture();
                            let _ = SendMessageW(
                                hwnd,
                                WM_NCLBUTTONDOWN,
                                Some(WPARAM(HTCAPTION as usize)),
                                Some(LPARAM(GetMessagePos() as isize)),
                            );
                        }
                    }
                    "preferences" => {
                        let _ = fs::write(&pref, req["data"].to_string());
                    }
                    "choose" | "location" => {
                        let folder = action == "location";
                        match dialog::pick(hwnd, folder) {
                            Ok(paths) => send(
                                &view,
                                if folder {
                                    json!({"type":"folder","path":paths.first()})
                                } else {
                                    json!({"type":"add","files":paths})
                                },
                            ),
                            Err(e) => {
                                send(&view, json!({"type":"pickerError","message":e.message()}))
                            }
                        }
                    }
                    "open" => {
                        if let Some(path) = req["path"].as_str() {
                            let dir = Path::new(path);
                            if !dir.is_absolute()
                                || !dir.is_dir()
                                || std::process::Command::new("explorer.exe")
                                    .arg(dir)
                                    .spawn()
                                    .is_err()
                            {
                                send(
                                    &view,
                                    json!({"type":"notice","message":"This folder is no longer available."}),
                                );
                            }
                        }
                    }
                    "cancel" => cancelled.store(true, Ordering::Relaxed),
                    "add" | "notice" => send(&view, req),
                    "inspect" | "preview" | "export" => {
                        if action == "export" {
                            if RUNNING.get() {
                                continue;
                            }
                            RUNNING.set(true);
                            cancelled.store(false, Ordering::Relaxed);
                        }
                        let _ = jobs.send(req);
                    }
                    _ => {}
                }
            }
            for data in results.try_iter() {
                if data["type"] == "done" || data["action"] == "export" {
                    RUNNING.set(false);
                }
                send(&view, data);
            }
        }
    }
    cancelled.store(true, Ordering::Relaxed);
    drop(jobs);
    let _ = worker.join();
    Ok(())
}

fn left_button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 }
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok();
        let result = initialized.map_err(anyhow::Error::from).and_then(|_| run());
        if let Err(e) = result {
            MessageBoxW(
                None,
                &HSTRING::from(format!("{e:#}")),
                w!("PDF2Alpha"),
                MB_ICONERROR | MB_OK,
            );
        }
        CoUninitialize();
    }
}
