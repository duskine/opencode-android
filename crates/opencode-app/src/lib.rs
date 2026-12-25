// Link gpui-mobile so its Android platform symbols are available.
extern crate gpui_mobile;

#[cfg(target_os = "android")]
use gpui::{prelude::*, App, Application, Render, Window, WindowOptions, div, SharedString};
#[cfg(target_os = "android")]
use gpui_mobile::android::jni;
#[cfg(target_os = "android")]
use opencode_core::chat;
#[cfg(target_os = "android")]
use std::sync::Arc;

#[cfg(target_os = "android")]
struct RootView {
    status: SharedString,
}

#[cfg(target_os = "android")]
impl Render for RootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        div().child(self.status.clone())
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("opencode-android"),
    );
    jni::install_panic_hook();
    log::info!("opencode-android: android_main entered");

    let _platform = jni::init_platform(&app);
    let shared = match jni::shared_platform() {
        Some(s) => s,
        None => {
            log::error!("opencode-android: shared_platform() returned None");
            return;
        }
    };

    Application::with_platform(shared.into_rc()).run(|cx: &mut App| {
        log::info!("opencode-android: opening window");
        let view = cx.new(|_cx| RootView { status: "OpenCode (Android) — running chat…".into() });
        // Kick off a streaming chat in the background.
        cx.spawn(async move |cx| {
            match chat::stream_openai("Say hello in one sentence.").await {
                Ok(text) => log::info!("chat result: {text}"),
                Err(e) => log::error!("chat error: {e}"),
            }
            let _ = cx;
            let _ = view;
        }).detach();
        cx.open_window(WindowOptions::default(), |_window, cx| {
            cx.new(|_cx| RootView { status: "OpenCode (Android)".into() })
        })
        .detach();
        cx.activate(true);
    });

    log::info!("opencode-android: Application.run returned");
}