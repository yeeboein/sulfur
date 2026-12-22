//! The one object QML talks to. Requests and replies are JSON, handled by `sulfur_core::api`.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Backend = super::BackendRust;

        /// Runs on a worker thread; `replied` arrives later with the same id.
        #[qinvokable]
        fn request(self: Pin<&mut Self>, id: i32, method: &QString, args: &QString);

        /// For things quick enough to wait for. Returns "" on failure.
        #[qinvokable]
        fn now(&self, method: &QString, args: &QString) -> QString;

        /// 0 follows the system, 1 is light, 2 is dark.
        #[qinvokable]
        #[cxx_name = "setTheme"]
        fn set_theme(&self, mode: i32);

        /// If `ok` is false, `json` is the error message.
        #[qsignal]
        fn replied(self: Pin<&mut Self>, id: i32, ok: bool, json: QString);
    }

    impl cxx_qt::Threading for Backend {}
}

use core::pin::Pin;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use sulfur_core::{api, Context};

#[derive(Default)]
pub struct BackendRust;

extern "C" {
    fn sulfur_set_theme(mode: i32);
}

fn handle(method: &str, args: &str) -> Result<String, String> {
    let args = serde_json::from_str(args).map_err(|e| e.to_string())?;
    let reply = api::call(&Context::from_env(), method, &args).map_err(|e| format!("{e:#}"))?;
    Ok(reply.to_string())
}

impl qobject::Backend {
    pub fn request(self: Pin<&mut Self>, id: i32, method: &QString, args: &QString) {
        let (method, args, qt) = (method.to_string(), args.to_string(), self.qt_thread());
        std::thread::spawn(move || {
            let result = handle(&method, &args);
            // Fails only if the window has gone, when nobody is waiting for the answer.
            let _ = qt.queue(move |backend| {
                let (ok, text) = match result {
                    Ok(t) => (true, t),
                    Err(t) => (false, t),
                };
                backend.replied(id, ok, QString::from(&text));
            });
        });
    }

    pub fn now(&self, method: &QString, args: &QString) -> QString {
        match handle(&method.to_string(), &args.to_string()) {
            Ok(t) => QString::from(&t),
            Err(e) => {
                eprintln!("sulfur: {method}: {e}");
                QString::default()
            }
        }
    }

    pub fn set_theme(&self, mode: i32) {
        // SAFETY: called on the GUI thread, like every invokable.
        unsafe { sulfur_set_theme(mode) }
    }
}
