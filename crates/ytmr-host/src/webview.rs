//! The WebView2 instance that runs the official YouTube Music page.

use std::{path::Path, sync::mpsc};

use serde_json::Value;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    Win32::{
        Foundation::{E_POINTER, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
    core::{Interface, PWSTR, w},
};

use ytmr_core::language::texts;

use crate::{Inbox, Input, Result};

const HOME: &str = "https://music.youtube.com/";
const BRIDGE: &str = include_str!("../js/bridge.js");

/// Playback starts from host commands, so there is never a user gesture in the
/// page. Media keys are left to the host's own SMTC session. The page is almost
/// never on screen, and drawing without the GPU saves about 130 MB of committed
/// memory and the peak while loading.
const BROWSER_ARGS: &str = "--autoplay-policy=no-user-gesture-required \
     --disable-features=HardwareMediaKeyHandling --disable-gpu";

pub struct WebView {
    hwnd: HWND,
    controller: ICoreWebView2Controller,
    webview: ICoreWebView2,
}

impl WebView {
    /// Starts hidden.
    pub fn create(user_data: &Path, number: u64, inbox: Inbox) -> Result<Self> {
        std::fs::create_dir_all(user_data)?;
        let hwnd = create_window()?;
        let environment = create_environment(user_data)?;
        let controller = create_controller(&environment, hwnd)?;
        let webview = unsafe { controller.CoreWebView2()? };

        // The window procedure needs the controller to follow resizes.
        unsafe {
            SetWindowLongPtrW(
                hwnd,
                GWLP_USERDATA,
                Box::into_raw(Box::new(controller.clone())) as isize,
            );
        }

        let view = Self {
            hwnd,
            controller,
            webview,
        };
        view.listen(number, inbox.clone())?;
        view.watch_for_crashes(number, inbox)?;
        view.skip_page_artwork(&environment)?;
        view.inject(BRIDGE)?;
        view.set_visible(false)?;
        unsafe {
            view.webview
                .Navigate(*CoTaskMemPWSTR::from(HOME).as_ref().as_pcwstr())?;
        }
        Ok(view)
    }

    /// Shows the page in front of other windows (used for signing in) or hides
    /// it and asks Chromium to give memory back. Playback continues either way.
    pub fn set_visible(&self, visible: bool) -> Result<()> {
        unsafe {
            let how = match visible {
                false => SW_HIDE,
                true if IsIconic(self.hwnd).as_bool() => SW_RESTORE,
                true => SW_SHOW,
            };
            let _ = ShowWindow(self.hwnd, how);
            on_visibility(self.hwnd, &self.controller, visible)?;
            if visible {
                let _ = SetForegroundWindow(self.hwnd);
            }
        }
        Ok(())
    }

    /// Sends a command to the bridge. Refused unless YouTube Music is loaded,
    /// so commands never reach the Google sign-in page.
    pub fn post(&self, message: &Value) -> Result<()> {
        if !on_music(&self.webview)? {
            return Err(texts().page_not_loaded.into());
        }
        let json = CoTaskMemPWSTR::from(message.to_string().as_str());
        unsafe {
            self.webview
                .PostWebMessageAsJson(*json.as_ref().as_pcwstr())?
        };
        Ok(())
    }

    pub fn is_visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd).as_bool() }
    }

    /// The browser's main process. Windows gives out what it and its helpers
    /// play; asking for our own process would only return silence.
    pub fn process(&self) -> Option<u32> {
        let mut id = 0;
        unsafe { self.webview.BrowserProcessId(&mut id).ok()? };
        (id != 0).then_some(id)
    }

    fn watch_for_crashes(&self, number: u64, inbox: Inbox) -> Result<()> {
        let handler = ProcessFailedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut kind = Default::default();
            unsafe { args.ProcessFailedKind(&mut kind)? };
            // Helper processes are restarted by the browser itself.
            if matches!(
                kind,
                COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                    | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
            ) {
                inbox.send(Input::PageCrashed(number));
            }
            Ok(())
        }));
        let mut token = 0;
        unsafe { self.webview.add_ProcessFailed(&handler, &mut token)? };
        Ok(())
    }

    fn listen(&self, number: u64, inbox: Inbox) -> Result<()> {
        let (hwnd, controller) = (self.hwnd, self.controller.clone());
        let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let (mut source, mut json) = (PWSTR::null(), PWSTR::null());
            unsafe {
                args.Source(&mut source)?;
                args.WebMessageAsJson(&mut json)?;
            }
            let json = take_pwstr(json);
            if is_music(&take_pwstr(source))
                && let Ok(message) = serde_json::from_str(&json)
            {
                unblock_media(hwnd, &controller, &message)?;
                inbox.send(Input::Page(number, message));
            }
            Ok(())
        }));
        let mut token = 0;
        unsafe { self.webview.add_WebMessageReceived(&handler, &mut token)? };
        Ok(())
    }

    /// Nobody sees the page while it is hidden, so do not download or decode
    /// its images and fonts.
    fn skip_page_artwork(&self, environment: &ICoreWebView2Environment) -> Result<()> {
        let all = CoTaskMemPWSTR::from("*");
        for context in [
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT,
        ] {
            unsafe {
                self.webview
                    .AddWebResourceRequestedFilter(*all.as_ref().as_pcwstr(), context)?
            };
        }
        let environment = environment.clone();
        let hwnd = self.hwnd;
        let handler = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            unsafe {
                if !IsWindowVisible(hwnd).as_bool() {
                    let response = environment.CreateWebResourceResponse(
                        None,
                        204,
                        w!("No Content"),
                        w!(""),
                    )?;
                    args.SetResponse(&response)?;
                }
            }
            Ok(())
        }));
        let mut token = 0;
        unsafe {
            self.webview
                .add_WebResourceRequested(&handler, &mut token)?
        };
        Ok(())
    }

    fn inject(&self, script: &str) -> Result<()> {
        let script = CoTaskMemPWSTR::from(script);
        let webview = self.webview.clone();
        AddScriptToExecuteOnDocumentCreatedCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| unsafe {
                webview
                    .AddScriptToExecuteOnDocumentCreated(*script.as_ref().as_pcwstr(), &handler)
                    .map_err(Error::WindowsError)
            }),
            Box::new(|status, _id| status),
        )
        .map_err(describe)
    }
}

impl Drop for WebView {
    fn drop(&mut self) {
        unsafe {
            let _ = self.controller.Close();
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

fn describe(e: webview2_com::Error) -> Box<dyn std::error::Error> {
    format!("WebView2: {e:?}").into()
}

fn is_music(url: &str) -> bool {
    url.starts_with(HOME)
}

fn on_music(webview: &ICoreWebView2) -> windows::core::Result<bool> {
    let mut source = PWSTR::null();
    unsafe { webview.Source(&mut source)? };
    Ok(is_music(&take_pwstr(source)))
}

/// Nothing works while the hidden page is somewhere else, such as on Google's
/// page after giving up on signing in.
fn return_to_music(controller: &ICoreWebView2Controller) -> windows::core::Result<()> {
    unsafe {
        let webview = controller.CoreWebView2()?;
        if !on_music(&webview)? {
            webview.Navigate(*CoTaskMemPWSTR::from(HOME).as_ref().as_pcwstr())?;
        }
    }
    Ok(())
}

/// Chromium does not load media in a page that has never been visible. While our
/// window is hidden, mark the freshly loaded page visible (nothing appears on
/// screen, the parent window is hidden) and drop back once something plays. The
/// bridge asks for the same when the page has to draw to clean up.
fn unblock_media(
    hwnd: HWND,
    controller: &ICoreWebView2Controller,
    message: &Value,
) -> windows::core::Result<()> {
    let page_visible = match (message["event"].as_str(), message["cause"].as_str()) {
        (Some("loading" | "tidy"), _) => true,
        (Some("tidied"), _) | (Some("state"), Some("playing")) => false,
        _ => return Ok(()),
    };
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() {
            controller.SetIsVisible(page_visible)?;
        }
    }
    Ok(())
}

unsafe fn on_visibility(
    hwnd: HWND,
    controller: &ICoreWebView2Controller,
    visible: bool,
) -> windows::core::Result<()> {
    unsafe {
        fit(hwnd, controller)?;
        controller.SetIsVisible(visible)?;
        controller
            .CoreWebView2()?
            .cast::<ICoreWebView2_19>()?
            .SetMemoryUsageTargetLevel(if visible {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
            } else {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            })
    }
}

unsafe fn fit(hwnd: HWND, controller: &ICoreWebView2Controller) -> windows::core::Result<()> {
    let mut rect = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut rect)?;
        controller.SetBounds(rect)
    }
}

fn create_environment(user_data: &Path) -> Result<ICoreWebView2Environment> {
    let options = CoreWebView2EnvironmentOptions::default();
    unsafe { options.set_additional_browser_arguments(BROWSER_ARGS.into()) };
    let options: ICoreWebView2EnvironmentOptions = options.into();
    let folder = CoTaskMemPWSTR::from(user_data.to_string_lossy().as_ref());

    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            CreateCoreWebView2EnvironmentWithOptions(
                None,
                *folder.as_ref().as_pcwstr(),
                &options,
                &handler,
            )
            .map_err(Error::WindowsError)
        }),
        Box::new(move |status, environment| {
            let _ = tx.send(status.and_then(|()| environment.ok_or_else(|| E_POINTER.into())));
            Ok(())
        }),
    )
    .map_err(describe)?;
    Ok(rx.recv()??)
}

fn create_controller(
    environment: &ICoreWebView2Environment,
    hwnd: HWND,
) -> Result<ICoreWebView2Controller> {
    let environment = environment.clone();
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            environment
                .CreateCoreWebView2Controller(hwnd, &handler)
                .map_err(Error::WindowsError)
        }),
        Box::new(move |status, controller| {
            let _ = tx.send(status.and_then(|()| controller.ok_or_else(|| E_POINTER.into())));
            Ok(())
        }),
    )
    .map_err(describe)?;
    Ok(rx.recv()??)
}

fn create_window() -> Result<HWND> {
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: w!("ytmr-page"),
            ..Default::default()
        };
        // Fails harmlessly when the page is opened again after sleeping.
        RegisterClassW(&class);
        Ok(CreateWindowExW(
            Default::default(),
            class.lpszClassName,
            w!("Otoha Music - YouTube Music"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1100,
            800,
            None,
            None,
            Some(instance),
            None,
        )?)
    }
}

extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let data = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ICoreWebView2Controller;
        match msg {
            WM_SIZE if !data.is_null() => {
                let _ = fit(hwnd, &*data);
                LRESULT(0)
            }
            // Closing the page window only hides it; the music keeps going.
            WM_CLOSE => {
                let _ = ShowWindow(hwnd, SW_HIDE);
                if !data.is_null() {
                    let _ = on_visibility(hwnd, &*data, false);
                    let _ = return_to_music(&*data);
                }
                LRESULT(0)
            }
            WM_NCDESTROY => {
                if !data.is_null() {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    drop(Box::from_raw(data));
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
