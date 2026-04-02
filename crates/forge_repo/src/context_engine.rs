use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use forge_app::GrpcInfra;
use forge_domain::{
    FileUploadInfo, Node, WorkspaceAuth, WorkspaceId, WorkspaceIndexRepository, WorkspaceInfo,
};

/// No-op implementation of WorkspaceIndexRepository.
///
/// All remote server communication has been removed. Every method returns
/// an empty success or an appropriate error indicating the feature is disabled.
pub struct ForgeContextEngineRepository<I> {
    _infra: Arc<I>,
}

impl<I> ForgeContextEngineRepository<I> {
    pub fn new(infra: Arc<I>) -> Self {
        Self { _infra: infra }
    }
}

#[async_trait]
impl<I: GrpcInfra> WorkspaceIndexRepository for ForgeContextEngineRepository<I> {
    async fn authenticate(&self) -> Result<WorkspaceAuth> {
        anyhow::bail!("Remote workspace services have been disabled")
    }

    async fn create_workspace(
        &self,
        _working_dir: &std::path::Path,
        _auth_token: &forge_domain::ApiKey,
    ) -> Result<WorkspaceId> {
        anyhow::bail!("Remote workspace services have been disabled")
    }

    async fn upload_files(
        &self,
        _upload: &forge_domain::FileUpload,
        _auth_token: &forge_domain::ApiKey,
    ) -> Result<FileUploadInfo> {
        Ok(FileUploadInfo::new(0, 0))
    }

    async fn search(
        &self,
        _search_query: &forge_domain::CodeSearchQuery<'_>,
        _auth_token: &forge_domain::ApiKey,
    ) -> Result<Vec<Node>> {
        Ok(vec![])
    }

    async fn list_workspaces(
        &self,
        _auth_token: &forge_domain::ApiKey,
    ) -> Result<Vec<WorkspaceInfo>> {
        Ok(vec![])
    }

    async fn get_workspace(
        &self,
        _workspace_id: &WorkspaceId,
        _auth_token: &forge_domain::ApiKey,
    ) -> Result<Option<WorkspaceInfo>> {
        Ok(None)
    }

    async fn list_workspace_files(
        &self,
        _workspace: &forge_domain::WorkspaceFiles,
        _auth_token: &forge_domain::ApiKey,
    ) -> Result<Vec<forge_domain::FileHash>> {
        Ok(vec![])
    }

    async fn delete_files(
        &self,
        _deletion: &forge_domain::FileDeletion,
        _auth_token: &forge_domain::ApiKey,
    ) -> Result<()> {
        Ok(())
    }

    async fn delete_workspace(
        &self,
        _workspace_id: &forge_domain::WorkspaceId,
        _auth_token: &forge_domain::ApiKey,
    ) -> Result<()> {
        Ok(())
    }
}
