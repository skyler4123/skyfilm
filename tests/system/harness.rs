use std::future::Future;
use std::net::SocketAddr;
use std::path::PathBuf;

use axum::serve;
use loco_rs::app::AppContext;
use loco_rs::testing::prelude::{boot_test_with_create_db, BootResultWrapper};
use skyfilm::app::App;
use thirtyfour::manager::BrowserKind;
use thirtyfour::prelude::*;
use thirtyfour::testing::run_browser_test;
use thirtyfour::ChromeCapabilities;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// A Loco app booted in-process and served on a real ephemeral TCP port.
///
/// The regular Loco request tests use `axum_test`, which never binds a
/// socket. A browser needs a real listener, so system tests boot the same
/// router and serve it here. Keeping the app in-process also means tests keep
/// the real [`AppContext`] and can seed or assert against the database and
/// mailer later.
struct TestApp {
    ctx: AppContext,
    base_url: String,
    shutdown: Option<oneshot::Sender<()>>,
    server: JoinHandle<()>,
    /// Keeps the per-test temporary SQLite database alive until teardown.
    _db: BootResultWrapper,
}

impl TestApp {
    async fn boot() -> Self {
        let boot = boot_test_with_create_db::<App>()
            .await
            .expect("test app should boot with a fresh database");
        let app_context = boot.app_context.clone();
        let router = boot
            .router
            .clone()
            .expect("server mode should produce a router");

        let listener = TcpListener::bind(("127.0.0.1", 0))
            .await
            .expect("should bind an ephemeral test port");
        let address = listener
            .local_addr()
            .expect("test listener should have a local address");
        let (shutdown_tx, shutdown_rx) = oneshot::channel();

        let server = tokio::spawn(async move {
            serve(
                listener,
                router.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .with_graceful_shutdown(async move {
                let _ = shutdown_rx.await;
            })
            .await
            .expect("test server should run");
        });

        Self {
            ctx: app_context,
            base_url: format!("http://{address}"),
            shutdown: Some(shutdown_tx),
            server,
            _db: boot,
        }
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        self.server.abort();
    }
}

/// Everything a system test needs beyond the browser session.
pub(crate) struct SystemContext {
    base_url: String,
    /// The live app context, for tests that need to seed or assert state.
    /// Kept even though the first home-page tests do not use it yet.
    #[allow(dead_code)]
    pub(crate) ctx: AppContext,
}

impl SystemContext {
    /// Build an absolute URL from an app path such as `/`.
    pub(crate) fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }
}

/// Run one browser test against a freshly booted app.
///
/// `run_browser_test` guarantees the WebDriver session is quit even when an
/// assertion panics, and the app is kept alive until the browser has finished.
pub(crate) async fn run_test<F, Fut>(test: F)
where
    F: FnOnce(WebDriver, SystemContext) -> Fut,
    Fut: Future<Output = WebDriverResult<()>>,
{
    let app = TestApp::boot().await;
    let context = SystemContext {
        base_url: app.base_url.clone(),
        ctx: app.ctx.clone(),
    };

    let outcome = run_browser_test(browser(), |driver| test(driver, context)).await;

    // Keep the server and its AppContext alive for the whole browser session.
    drop(app);

    if let Err(error) = outcome {
        panic!(
            "system test failed: {error:?}\n\n\
             If Chrome failed to start, run ./bin/setup-e2e and retry."
        );
    }
}

/// A headless Chrome session.
///
/// The pinned Chrome for Testing install created by `./bin/setup-e2e` is used
/// automatically. `E2E_CHROME_BINARY` and `E2E_CHROMEDRIVER` override it, and
/// without either thirtyfour's managed mode finds (or downloads) a matching
/// system browser/driver.
async fn browser() -> WebDriverResult<WebDriver> {
    let caps: ChromeCapabilities = chrome_capabilities()?;
    let mut manager = WebDriver::managed(caps);

    if let Some(path) =
        binary_from_env_or_pinned("E2E_CHROMEDRIVER", ".e2e/chromedriver-linux64/chromedriver")
    {
        manager = manager.driver_binary(BrowserKind::Chrome, path);
    }

    manager.await
}

fn chrome_capabilities() -> WebDriverResult<ChromeCapabilities> {
    let mut caps = DesiredCapabilities::chrome();

    if std::env::var("E2E_HEADED").as_deref() != Ok("1") {
        caps.set_headless()?;
    }

    // Reliable inside CI containers, where user namespaces or /dev/shm are
    // often too small for Chrome's defaults.
    caps.add_arg("--no-sandbox")?;
    caps.add_arg("--disable-dev-shm-usage")?;
    caps.add_arg("--disable-gpu")?;
    caps.add_arg("--window-size=1280,900")?;

    if let Some(binary) =
        binary_from_env_or_pinned("E2E_CHROME_BINARY", ".e2e/chrome-linux64/chrome")
    {
        let binary = binary.display().to_string();
        caps.set_binary(&binary)?;
    }

    Ok(caps)
}

fn binary_from_env_or_pinned(variable: &str, relative: &str) -> Option<PathBuf> {
    if let Some(path) = std::env::var_os(variable) {
        return Some(PathBuf::from(path));
    }

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative);
    path.is_file().then_some(path)
}
