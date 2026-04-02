use tonic::transport::Channel;

/// No-op gRPC client stub. Remote server communication has been disabled.
#[derive(Clone)]
pub struct ForgeGrpcClient;

impl ForgeGrpcClient {
    pub fn new(_server_url: url::Url) -> Self {
        Self
    }

    /// Returns a dummy channel. No actual connection is established.
    pub fn channel(&self) -> Channel {
        Channel::from_static("http://[::1]:1").connect_lazy()
    }

    pub fn hydrate(&self) {}
}
