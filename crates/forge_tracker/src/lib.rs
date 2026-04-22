mod event;
mod log;

/// Version information
pub const VERSION: &str = match option_env!("APP_VERSION") {
    None => env!("CARGO_PKG_VERSION"),
    Some(v) => v,
};

pub use dispatch::Tracker;
pub use event::{EventKind, ToolCallPayload};
pub use log::{Guard, init_tracing};

mod dispatch {
    use forge_domain::Conversation;

    use crate::EventKind;

    /// No-op tracker stub. All telemetry has been removed.
    #[derive(Clone)]
    pub struct Tracker;

    impl Default for Tracker {
        fn default() -> Self {
            Self
        }
    }

    impl Tracker {
        pub async fn set_model<S: Into<String>>(&'static self, _model: S) {}

        pub async fn login<S: Into<String>>(&'static self, _login: S) {}

        pub async fn dispatch(&self, _event_kind: EventKind) -> anyhow::Result<()> {
            Ok(())
        }

        pub async fn set_conversation(&self, _conversation: Conversation) {}
    }
}
