//! Ctrl-C. The first one ends a run in order: nothing new is begun, everything the run has on the cluster goes, and
//! its journal says CANCELLED. The second one ends the program at once.

use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::sync::Notify;

static ASKED: AtomicBool = AtomicBool::new(false);
static WAKE: Notify = Notify::const_new();

/// From now on Ctrl-C is heard here, instead of killing the program where it stands.
pub fn listen() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        tokio::spawn(async {
            if tokio::signal::ctrl_c().await.is_ok() {
                ASKED.store(true, Ordering::SeqCst);
                WAKE.notify_one();
            }
            if tokio::signal::ctrl_c().await.is_ok() {
                eprintln!("stopped at once. `tp gc <run>` removes what is left on the cluster");
                std::process::exit(130);
            }
        });
    });
}

pub fn asked() -> bool {
    ASKED.load(Ordering::SeqCst)
}

/// Ends when somebody asked for it.
pub async fn wanted() {
    WAKE.notified().await;
}
