// Link gpui-mobile so its Android platform symbols are available.
extern crate gpui_mobile;

#[cfg(target_os = "android")]
use gpui::{prelude::*, App, Application, Render, Window, WindowOptions, div};
#[cfg(target_os = "android")]
use gpui_mobile::android::jni;
#[cfg(target_os = "android")]
use opencode_core::{agent_loop, sessions::Sessions, store::Store};

#[cfg(target_os = "android")]
struct RootView {
    status: String,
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
        // Create an in-memory session store and run one agent turn.
        if let Ok(store) = Store::in_memory() {
            let sessions = Sessions::new(store);
            if let Ok(s) = sessions.create("s1", "/workspace") {
                log::info!("session created: {}", s.id);
            }
        }
        cx.spawn(async |_cx| {
            match agent_loop::run_agent("List the files in the current directory.", 5).await {
                Ok(text) => log::info!("agent result: {text}"),
                Err(e) => log::error!("agent error: {e}"),
            }
        }).detach();
        cx.open_window(WindowOptions::default(), |_window, cx| {
            cx.new(|_cx| RootView { status: "OpenCode (Android)".into() })
        })
        .detach();
        cx.activate(true);
    });

    log::info!("opencode-android: Application.run returned");
}