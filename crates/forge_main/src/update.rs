use std::sync::Arc;

use forge_api::API;
use forge_config::Update;

/// Auto-update has been removed. This is a no-op stub.
pub async fn on_update(_api: Arc<impl API>, _update: Option<&Update>) {}
