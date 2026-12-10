use ethos_core::utils::junit::JunitOutput;
use friendshipper::engine::router::OpenUrlForPathRequest;
use tracing::error;

use ethos_core::artifact_sync::SyncKind;

use ethos_core::storage::{ArtifactEntry, ArtifactList};
use ethos_core::tauri::command::check_error;
use ethos_core::tauri::error::{json_response, TauriError};
use ethos_core::tauri::State;
use ethos_core::types::builds::SyncClientRequest;
use ethos_core::types::config::{AppConfig, DynamicConfig, UnrealVerSelDiagResponse};
use ethos_core::types::gameserver::{GameServerResults, LaunchRequest};
use ethos_core::types::github::merge_queue::get_merge_queue::GetMergeQueueRepositoryMergeQueue;
use ethos_core::types::github::pulls::get_pull_requests::GetPullRequestsSearchEdgesNodeOnPullRequest;
use ethos_core::types::playtests::{
    AssignUserRequest, CreatePlaytestRequest, Playtest, UnassignUserRequest, UpdatePlaytestRequest,
};
use ethos_core::types::project::ProjectConfig;
use ethos_core::types::repo::{
    BranchAnalysis, BranchCleanupCandidates, BranchCleanupRequest, BranchCleanupResult, BranchInfo,
    BranchPullRequest, BranchPullRequestResult, ChangeSet, CommitFileInfo, CommitInfo,
    CreateBranchPullRequestRequest, CreateBranchRequest, CreateBranchResponse,
    EditorBinariesStatus, FileHistoryResponse, OpenConflictFileRequest, PushRequest,
    RebaseCommitInfo, RebaseFinishResponse, RebasePreflight, RebaseState, RepoDirectoryListing,
    RepoStatus, ResolveConflictRequest, Snapshot, SwitchBranchRequest, SwitchBranchResponse,
    UnresolveConflictRequest,
};
use ethos_core::types::utrace::{
    DownloadTraceRequest, OpenTraceRequest, RecentTracesResponse, TraceEntry,
};
use friendshipper::builds::router::{ActiveBuild, GetWorkflowsResponse};
use friendshipper::repo::operations::diagnostics::{
    ArtifactStatus, IncomingEngineChange, VerifyResponse,
};
use friendshipper::repo::operations::{
    ImportZippedChangesRequest, RestoreFileToRevisionRequest, RestoreSnapshotRequest,
    SaveChangeSetRequest, SaveSnapshotRequest, ZipLocalChangesRequest,
};

// Update the TauriError creation to include status_code
async fn create_tauri_error(res: reqwest::Response) -> TauriError {
    let status = res.status().as_u16();
    let message = res
        .text()
        .await
        .unwrap_or_else(|_| "Failed to read response body".to_string());
    TauriError {
        message,
        status_code: status,
    }
}

// Update the error checking function
fn is_error_status(status: reqwest::StatusCode) -> bool {
    status.is_client_error() || status.is_server_error()
}

#[tauri::command]
pub async fn get_unrealversionselector_status(
    state: tauri::State<'_, State>,
) -> Result<UnrealVerSelDiagResponse, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/system/diagnostics/unrealversionselector",
            state.server_url
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_object_count(
    state: tauri::State<'_, State>,
) -> Result<ethos_core::types::repo::ObjectCountResponse, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/repo/diagnostics/object-count",
            state.server_url
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_incoming_engine_change(
    state: tauri::State<'_, State>,
) -> Result<IncomingEngineChange, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/repo/diagnostics/incoming-engine",
            state.server_url
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_artifact_status(
    state: tauri::State<'_, State>,
) -> Result<Vec<ArtifactStatus>, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/diagnostics/artifacts", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn verify_artifact(
    state: tauri::State<'_, State>,
    kind: SyncKind,
) -> Result<VerifyResponse, TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/repo/diagnostics/verify/{}",
            state.server_url,
            kind.as_str()
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn run_git_gc(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/diagnostics/gc", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

#[tauri::command]
pub async fn get_github_status(
    state: tauri::State<'_, State>,
) -> Result<ethos_core::types::github::status::GitHubStatusResponse, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/repo/diagnostics/github-status",
            state.server_url
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

// Config
#[tauri::command]
pub async fn get_dynamic_config(
    state: tauri::State<'_, State>,
) -> Result<DynamicConfig, TauriError> {
    let res = state
        .client
        .get(format!("{}/config/dynamic", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_project_config(
    state: tauri::State<'_, State>,
) -> Result<Vec<ProjectConfig>, TauriError> {
    let res = state
        .client
        .get(format!("{}/config/projects", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

// Commits
#[tauri::command]
pub async fn get_build(
    state: tauri::State<'_, State>,
    commit: String,
    project: Option<String>,
) -> Result<ArtifactEntry, TauriError> {
    let mut req = state.client.get(format!(
        "{}/builds/commit?commit={}",
        state.server_url, commit
    ));

    if let Some(project) = project {
        req = req.query(&[("project", project)]);
    }

    match req.send().await {
        Ok(res) => {
            if is_error_status(res.status()) {
                Err(create_tauri_error(res).await)
            } else {
                match res.json::<ArtifactEntry>().await {
                    Ok(res) => Ok(res),
                    Err(err) => Err(TauriError {
                        message: err.to_string(),
                        status_code: 0,
                    }),
                }
            }
        }
        Err(err) => Err(TauriError {
            message: err.to_string(),
            status_code: 0,
        }),
    }
}

#[tauri::command]
pub async fn get_active_builds(
    state: tauri::State<'_, State>,
) -> Result<Vec<ActiveBuild>, TauriError> {
    let req = state
        .client
        .get(format!("{}/builds/active", state.server_url));

    match req.send().await {
        Ok(res) => {
            if is_error_status(res.status()) {
                Err(create_tauri_error(res).await)
            } else {
                match res.json::<Vec<ActiveBuild>>().await {
                    Ok(res) => Ok(res),
                    Err(err) => Err(TauriError {
                        message: err.to_string(),
                        status_code: 0,
                    }),
                }
            }
        }
        Err(err) => Err(TauriError {
            message: err.to_string(),
            status_code: 0,
        }),
    }
}

#[tauri::command]
pub async fn get_builds(
    state: tauri::State<'_, State>,
    limit: Option<u32>,
    project: Option<String>,
) -> Result<ArtifactList, TauriError> {
    let mut req = state.client.get(format!("{}/builds", state.server_url));

    if let Some(limit) = limit {
        req = req.query(&[("limit", limit)]);
    }

    if let Some(project) = project {
        req = req.query(&[("project", project)]);
    }

    match req.send().await {
        Ok(res) => {
            if is_error_status(res.status()) {
                Err(create_tauri_error(res).await)
            } else {
                match res.json::<ArtifactList>().await {
                    Ok(res) => Ok(res),
                    Err(err) => Err(TauriError {
                        message: err.to_string(),
                        status_code: 0,
                    }),
                }
            }
        }
        Err(err) => Err(TauriError {
            message: err.to_string(),
            status_code: 0,
        }),
    }
}

#[tauri::command]
pub async fn show_commit_files(
    state: tauri::State<'_, State>,
    commit: String,
    stash: bool,
) -> Result<Vec<CommitFileInfo>, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/repo/show?commit={}&stash={}",
            state.server_url, commit, stash
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn list_repo_directory(
    state: tauri::State<'_, State>,
    path: String,
) -> Result<RepoDirectoryListing, TauriError> {
    let encoded = urlencoding::encode(&path);
    let res = state
        .client
        .get(format!("{}/repo/browse?path={}", state.server_url, encoded))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_file_history(
    state: tauri::State<'_, State>,
    path: String,
) -> Result<FileHistoryResponse, TauriError> {
    let encoded = urlencoding::encode(&path);
    let res = state
        .client
        .get(format!(
            "{}/repo/file-history?path={}",
            state.server_url, encoded
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn restore_file_to_revision(
    state: tauri::State<'_, State>,
    req: RestoreFileToRevisionRequest,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/restore-file", state.server_url))
        .json(&req)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

#[tauri::command]
pub async fn get_commit_info(
    state: tauri::State<'_, State>,
    sha: String,
) -> Result<CommitInfo, TauriError> {
    let encoded = urlencoding::encode(&sha);
    let res = state
        .client
        .get(format!(
            "{}/repo/commit-info?sha={}",
            state.server_url, encoded
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn verify_build(
    state: tauri::State<'_, State>,
    commit: String,
) -> Result<bool, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/builds/server/verify?commit={}",
            state.server_url, commit
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn update_app_config(
    state: tauri::State<'_, State>,
    config: AppConfig,
    token: Option<String>,
    new_project: bool,
) -> Result<String, TauriError> {
    let url = match token {
        Some(token) => format!(
            "{}/config?new_project={}&token={}",
            state.server_url, new_project, token
        ),
        None => format!("{}/config?new_project={}", state.server_url, new_project),
    };

    let res = state.client.post(url).json(&config.clone()).send().await?;

    if res.status().is_client_error() || res.status().is_server_error() {
        let status_code = res.status().as_u16();
        let body = res.text().await?;
        return Err(TauriError {
            message: body,
            status_code,
        });
    }

    Ok(res.text().await?)
}

#[tauri::command]
pub async fn sync_client(
    state: tauri::State<'_, State>,
    req: SyncClientRequest,
) -> Result<bool, TauriError> {
    let res = state
        .client
        .post(format!("{}/builds/client/sync", state.server_url))
        .json(&req)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn cancel_download(
    state: tauri::State<'_, State>,
    kind: SyncKind,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/builds/cancel/{}",
            state.server_url,
            kind.as_str()
        ))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        error!("Error cancelling download: {}", err.message);
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn wipe_client_data(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/builds/client/wipe", state.server_url))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        error!("Error wiping client data: {}", err.message);
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn reset_repo(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/reset", state.server_url))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        error!("Error resetting repo: {}", err.message);
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn refetch_repo(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/refetch", state.server_url))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        error!("Error refetching repo: {}", err.message);
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn run_maintenance(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/maintenance", state.server_url))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        error!("Error running maintenance: {}", err.message);
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn reset_repo_to_commit(
    state: tauri::State<'_, State>,
    commit: String,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/reset/{}", state.server_url, commit))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        error!("Error resetting repo to commit {}: {}", commit, err.message);
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn list_branches(
    state: tauri::State<'_, State>,
    all: bool,
) -> Result<Vec<BranchInfo>, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/branch/list?all={}", state.server_url, all))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn create_branch(
    state: tauri::State<'_, State>,
    slug: String,
) -> Result<CreateBranchResponse, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/create", state.server_url))
        .json(&CreateBranchRequest { slug })
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn switch_branch(
    state: tauri::State<'_, State>,
    branch: String,
) -> Result<SwitchBranchResponse, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/switch", state.server_url))
        .json(&SwitchBranchRequest { branch })
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_branch_analysis(
    state: tauri::State<'_, State>,
) -> Result<BranchAnalysis, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/branch/analysis", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_branch_open_pr(
    state: tauri::State<'_, State>,
) -> Result<Option<BranchPullRequest>, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/branch/pr/open", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn create_branch_pull_request(
    state: tauri::State<'_, State>,
    req: CreateBranchPullRequestRequest,
) -> Result<BranchPullRequestResult, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/pr", state.server_url))
        .json(&req)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn enqueue_branch_pull_request(
    state: tauri::State<'_, State>,
) -> Result<BranchPullRequestResult, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/pr/enqueue", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_branch_cleanup_candidates(
    state: tauri::State<'_, State>,
) -> Result<BranchCleanupCandidates, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/repo/branch/cleanup/candidates",
            state.server_url
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn cleanup_branches(
    state: tauri::State<'_, State>,
    req: BranchCleanupRequest,
) -> Result<Vec<BranchCleanupResult>, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/cleanup", state.server_url))
        .json(&req)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_rebase_state(state: tauri::State<'_, State>) -> Result<RebaseState, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/branch/rebase/state", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_rebase_preflight(
    state: tauri::State<'_, State>,
) -> Result<RebasePreflight, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/branch/rebase/preflight", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn start_rebase(state: tauri::State<'_, State>) -> Result<RebaseState, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/rebase/start", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn resolve_rebase_conflict(
    state: tauri::State<'_, State>,
    req: ResolveConflictRequest,
) -> Result<RebaseState, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/rebase/resolve", state.server_url))
        .json(&req)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn unresolve_rebase_conflict(
    state: tauri::State<'_, State>,
    req: UnresolveConflictRequest,
) -> Result<RebaseState, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/rebase/unresolve", state.server_url))
        .json(&req)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn open_rebase_conflict_file(
    state: tauri::State<'_, State>,
    req: OpenConflictFileRequest,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/rebase/open-file", state.server_url))
        .json(&req)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

#[tauri::command]
pub async fn continue_rebase(state: tauri::State<'_, State>) -> Result<RebaseState, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/rebase/continue", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn abort_guided_rebase(
    state: tauri::State<'_, State>,
) -> Result<RebaseState, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/rebase/abort", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn finish_rebase(
    state: tauri::State<'_, State>,
) -> Result<RebaseFinishResponse, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/rebase/finish", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn redo_rebase(state: tauri::State<'_, State>) -> Result<RebaseState, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/rebase/redo", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn reset_rebase_to_backup(
    state: tauri::State<'_, State>,
) -> Result<RebaseState, TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/repo/branch/rebase/reset-to-backup",
            state.server_url
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn dismiss_rebase_state(
    state: tauri::State<'_, State>,
) -> Result<RebaseState, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/rebase/dismiss", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn trigger_editor_rebuild(
    state: tauri::State<'_, State>,
) -> Result<RebaseCommitInfo, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/rebuild-editor", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_editor_binaries_status(
    state: tauri::State<'_, State>,
) -> Result<EditorBinariesStatus, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/branch/editor-binaries", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

// Argo
#[tauri::command]
pub async fn get_workflows(
    state: tauri::State<'_, State>,
    engine: bool,
    project: Option<String>,
) -> Result<GetWorkflowsResponse, TauriError> {
    let mut req = state
        .client
        .get(format!("{}/builds/workflows", state.server_url))
        .query(&[("engine", engine)]);

    if let Some(project) = project {
        req = req.query(&[("project", project)]);
    }

    let res = req.send().await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_workflow_node_logs(
    state: tauri::State<'_, State>,
    workflow_name: String,
    node_id: String,
) -> Result<String, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/builds/workflows/logs?workflowName={}&nodeId={}",
            state.server_url, workflow_name, node_id
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.text().await?)
}

#[tauri::command]
pub async fn get_workflow_junit_artifact(
    state: tauri::State<'_, State>,
    uid: String,
    node_id: String,
) -> Result<Option<JunitOutput>, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/builds/workflows/junit?uid={}&nodeId={}",
            state.server_url, uid, node_id
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_workflow_nodes(
    state: tauri::State<'_, State>,
    name: String,
) -> Result<ethos_core::types::argo::workflow::Workflow, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/builds/workflows/nodes?name={}",
            state.server_url, name
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn stop_workflow(
    state: tauri::State<'_, State>,
    workflow: String,
) -> Result<String, TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/builds/workflows/stop?workflow={}",
            state.server_url, workflow
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.text().await?)
}

#[tauri::command]
pub async fn create_promote_build_workflow(
    state: tauri::State<'_, State>,
    request: ethos_core::types::argo::workflow::CreatePromoteBuildWorkflowRequest,
) -> Result<ethos_core::types::argo::workflow::Workflow, TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/builds/workflows/promote-build",
            state.server_url
        ))
        .json(&request)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

// Repo
#[tauri::command]
pub async fn get_repo_status(
    state: tauri::State<'_, State>,
    skip_dll_check: bool,
    allow_offline_communication: bool,
    fetch_first: bool,
) -> Result<RepoStatus, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/repo/status?&skipDllCheck={}&allowOfflineCommunication={}&fetchFirst={}",
            state.server_url, skip_dll_check, allow_offline_communication, fetch_first
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }
    Ok(res.json().await?)
}

#[tauri::command]
pub async fn list_snapshots(state: tauri::State<'_, State>) -> Result<Vec<Snapshot>, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/snapshots", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn restore_snapshot(
    state: tauri::State<'_, State>,
    commit: String,
    files: Option<Vec<String>>,
    overwrite_local: Option<bool>,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/snapshots/restore", state.server_url))
        .json(&RestoreSnapshotRequest {
            commit,
            files,
            overwrite_local: overwrite_local.unwrap_or(false),
        })
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn preview_snapshot(
    state: tauri::State<'_, State>,
    commit: String,
) -> Result<serde_json::Value, TauriError> {
    let encoded = urlencoding::encode(&commit);
    let res = state
        .client
        .get(format!(
            "{}/repo/snapshots/preview?commit={}",
            state.server_url, encoded
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn save_snapshot(
    state: tauri::State<'_, State>,
    message: String,
    files: Vec<String>,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/snapshots/save", state.server_url))
        .json(&SaveSnapshotRequest { message, files })
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }
    Ok(())
}

#[tauri::command]
pub async fn delete_snapshot(
    state: tauri::State<'_, State>,
    commit: String,
) -> Result<(), TauriError> {
    let res = state
        .client
        .delete(format!(
            "{}/repo/snapshots?commit={}",
            state.server_url, commit
        ))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }
    Ok(())
}

#[tauri::command]
pub async fn save_changeset(
    state: tauri::State<'_, State>,
    change_sets: Vec<ChangeSet>,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/changeset/save", state.server_url))
        .json(&SaveChangeSetRequest { change_sets })
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn load_changeset(state: tauri::State<'_, State>) -> Result<Vec<ChangeSet>, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/changeset/load", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    let body = res.text().await?;
    let json = serde_json::from_str(&body).map_err(|e| TauriError {
        message: e.to_string(),
        status_code: 0,
    })?;

    Ok(json)
}

#[tauri::command]
pub async fn zip_local_changes(
    state: tauri::State<'_, State>,
    files: Vec<String>,
    destination: String,
) -> Result<serde_json::Value, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/zip/local-changes", state.server_url))
        .json(&ZipLocalChangesRequest { files, destination })
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn preview_import_zip(
    state: tauri::State<'_, State>,
    source: String,
) -> Result<serde_json::Value, TauriError> {
    let encoded = urlencoding::encode(&source);
    let res = state
        .client
        .get(format!(
            "{}/repo/zip/import/preview?source={}",
            state.server_url, encoded
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn import_zipped_changes(
    state: tauri::State<'_, State>,
    source: String,
    files: Option<Vec<String>>,
) -> Result<serde_json::Value, TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/zip/import", state.server_url))
        .json(&ImportZippedChangesRequest { source, files })
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn quick_submit(
    state: tauri::State<'_, State>,
    req: PushRequest,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/gh/submit", state.server_url))
        .json(&req)
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn submit_to_branch(
    state: tauri::State<'_, State>,
    req: PushRequest,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/branch/submit", state.server_url))
        .json(&req)
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }

    Ok(())
}

// GitHub
#[tauri::command]
pub async fn get_pull_request(
    state: tauri::State<'_, State>,
    id: u64,
) -> Result<serde_json::Value, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/gh/pulls/{}", state.server_url, id))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    let body = res.text().await?;
    let json = serde_json::from_str(&body).map_err(|e| TauriError {
        message: e.to_string(),
        status_code: 0,
    })?;

    Ok(json)
}

#[tauri::command]
pub async fn get_pull_requests(
    state: tauri::State<'_, State>,
    limit: i64,
) -> Result<Vec<GetPullRequestsSearchEdgesNodeOnPullRequest>, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/repo/gh/pulls?limit={}",
            state.server_url, limit
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_merge_queue(
    state: tauri::State<'_, State>,
) -> Result<GetMergeQueueRepositoryMergeQueue, TauriError> {
    let res = state
        .client
        .get(format!("{}/repo/gh/queue", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

// Servers
#[tauri::command]
pub async fn get_servers(
    state: tauri::State<'_, State>,
    commit: Option<String>,
    agones: Option<bool>,
) -> Result<Vec<GameServerResults>, TauriError> {
    let mut req = state.client.get(format!("{}/servers", state.server_url));

    if let Some(commit) = commit {
        req = req.query(&[("commit", commit)]);
    }
    if agones == Some(true) {
        req = req.query(&[("agones", "true")]);
    }

    match req.send().await {
        Ok(res) => {
            if is_error_status(res.status()) {
                Err(create_tauri_error(res).await)
            } else {
                match res.json::<Vec<GameServerResults>>().await {
                    Ok(res) => Ok(res),
                    Err(err) => Err(TauriError {
                        message: err.to_string(),
                        status_code: 0,
                    }),
                }
            }
        }
        Err(err) => Err(TauriError {
            message: err.to_string(),
            status_code: 0,
        }),
    }
}

#[tauri::command]
pub async fn init_additional_clusters(
    state: tauri::State<'_, State>,
) -> Result<Vec<String>, TauriError> {
    let res = state
        .client
        .post(format!("{}/servers/clusters/init", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_cluster_servers(
    state: tauri::State<'_, State>,
    cluster: Option<String>,
    commit: Option<String>,
    agones: Option<bool>,
) -> Result<Vec<GameServerResults>, TauriError> {
    let mut req = state
        .client
        .get(format!("{}/servers/clusters/list", state.server_url));

    if let Some(cluster) = cluster {
        req = req.query(&[("cluster", cluster)]);
    }
    if let Some(commit) = commit {
        req = req.query(&[("commit", commit)]);
    }
    if agones == Some(true) {
        req = req.query(&[("agones", "true")]);
    }

    match req.send().await {
        Ok(res) => {
            if is_error_status(res.status()) {
                Err(create_tauri_error(res).await)
            } else {
                match res.json::<Vec<GameServerResults>>().await {
                    Ok(res) => Ok(res),
                    Err(err) => Err(TauriError {
                        message: err.to_string(),
                        status_code: 0,
                    }),
                }
            }
        }
        Err(err) => Err(TauriError {
            message: err.to_string(),
            status_code: 0,
        }),
    }
}

#[tauri::command]
pub async fn get_server(
    state: tauri::State<'_, State>,
    name: &str,
) -> Result<GameServerResults, TauriError> {
    let res = state
        .client
        .get(format!("{}/servers/{}", state.server_url, name))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn launch_server(
    state: tauri::State<'_, State>,
    req: LaunchRequest,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/servers", state.server_url))
        .json(&req)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

/// The query naming which server a server action is for: an Agones server, and the cluster it was listed
/// from, or neither for Friendshipper's own servers.
fn server_target(cluster: Option<String>, agones: Option<bool>) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    if agones == Some(true) {
        query.push(("agones", "true".to_string()));
        if let Some(cluster) = cluster.filter(|c| !c.is_empty()) {
            query.push(("cluster", cluster));
        }
    }
    query
}

#[tauri::command]
pub async fn terminate_server(
    state: tauri::State<'_, State>,
    name: String,
    cluster: Option<String>,
    agones: Option<bool>,
) -> Result<(), TauriError> {
    let res = state
        .client
        .delete(format!("{}/servers/{}", state.server_url, name))
        .query(&server_target(cluster, agones))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn download_server_logs(
    state: tauri::State<'_, State>,
    name: String,
    cluster: Option<String>,
    agones: Option<bool>,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/servers/{}/logs", state.server_url, name))
        .query(&server_target(cluster, agones))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn copy_profile_data_from_gameserver(
    state: tauri::State<'_, State>,
    name: String,
    cluster: Option<String>,
    agones: Option<bool>,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/servers/{}/profile", state.server_url, name))
        .query(&server_target(cluster, agones))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn open_logs_folder(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/servers/open-logs", state.server_url))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn start_gameserver_log_tail(
    state: tauri::State<'_, State>,
    name: String,
    cluster: Option<String>,
    agones: Option<bool>,
) -> Result<(), TauriError> {
    state
        .client
        .post(format!("{}/servers/{}/logs/tail", state.server_url, name))
        .query(&server_target(cluster, agones))
        .send()
        .await?;
    Ok(())
}

#[tauri::command]
pub async fn stop_gameserver_log_tail(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    state
        .client
        .post(format!("{}/servers/logs/stop", state.server_url))
        .send()
        .await?;
    Ok(())
}

#[tauri::command]
pub async fn start_workflow_log_tail(
    state: tauri::State<'_, State>,
    workflow_name: String,
    node_id: String,
) -> Result<(), TauriError> {
    state
        .client
        .post(format!(
            "{}/builds/workflows/{}/{}/logs/tail",
            state.server_url, workflow_name, node_id
        ))
        .send()
        .await?;
    Ok(())
}

#[tauri::command]
pub async fn stop_workflow_log_tail(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    state
        .client
        .post(format!("{}/builds/workflows/logs/stop", state.server_url))
        .send()
        .await?;
    Ok(())
}

// Playtests
#[tauri::command]
pub async fn get_playtests(state: tauri::State<'_, State>) -> Result<Vec<Playtest>, TauriError> {
    let response = state
        .client
        .get(format!("{}/playtests", state.server_url))
        .send()
        .await?;

    json_response(response).await
}

#[tauri::command]
pub async fn assign_user_to_group(
    state: tauri::State<'_, State>,
    req: AssignUserRequest,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/playtests/assign", state.server_url))
        .json(&req)
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn unassign_user_from_playtest(
    state: tauri::State<'_, State>,
    req: UnassignUserRequest,
) -> Result<(), TauriError> {
    state
        .client
        .post(format!("{}/playtests/unassign", state.server_url))
        .json(&req)
        .send()
        .await?;
    Ok(())
}

#[tauri::command]
pub async fn create_playtest(
    state: tauri::State<'_, State>,
    req: CreatePlaytestRequest,
) -> Result<(), TauriError> {
    state
        .client
        .post(format!("{}/playtests", state.server_url))
        .json(&req)
        .send()
        .await?;
    Ok(())
}

#[tauri::command]
pub async fn update_playtest(
    state: tauri::State<'_, State>,
    playtest: String,
    req: UpdatePlaytestRequest,
) -> Result<(), TauriError> {
    state
        .client
        .put(format!("{}/playtests/{}", state.server_url, playtest))
        .json(&req)
        .send()
        .await?;
    Ok(())
}

#[tauri::command]
pub async fn delete_playtest(
    state: tauri::State<'_, State>,
    playtest: String,
) -> Result<(), TauriError> {
    state
        .client
        .delete(format!("{}/playtests/{}", state.server_url, playtest))
        .send()
        .await?;
    Ok(())
}

// Project
#[tauri::command]
pub async fn open_project(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/project/open-project", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

#[tauri::command]
pub async fn force_download_dlls(
    state: tauri::State<'_, State>,
    commit: Option<String>,
) -> Result<(), TauriError> {
    let mut request = state
        .client
        .post(format!("{}/repo/download-dlls", state.server_url));

    // Absent means "whatever a pull would fetch", which is what every caller but the two
    // that report a mismatch wants.
    if let Some(commit) = commit {
        request = request.query(&[("commit", commit)]);
    }

    let res = request.send().await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

#[tauri::command]
pub async fn force_download_engine(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/download-engine", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

#[tauri::command]
pub async fn reset_engine(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/repo/reset-engine", state.server_url))
        .send()
        .await?;

    if let Some(err) = check_error(res.status(), res.text().await?).await {
        error!("Error reset engine: {}", err.message);
        return Err(err);
    }

    Ok(())
}

#[tauri::command]
pub async fn reinstall_git_hooks(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/project/install-git-hooks?refresh=true",
            state.server_url
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

#[tauri::command]
pub async fn install_build_tools(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/project/install-build-tools", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

#[tauri::command]
pub async fn sync_engine_commit_with_uproject(
    state: tauri::State<'_, State>,
) -> Result<String, TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/project/sync-engine-commit-with-uproject",
            state.server_url
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    let response_text = res.text().await?;
    Ok(response_text)
}

#[tauri::command]
pub async fn sync_uproject_commit_with_engine(
    state: tauri::State<'_, State>,
) -> Result<String, TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/project/sync-uproject-commit-with-engine",
            state.server_url
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    let response_text = res.text().await?;
    Ok(response_text)
}

#[tauri::command]
pub async fn check_engine_ready(state: tauri::State<'_, State>) -> Result<bool, TauriError> {
    let res = state
        .client
        .post(format!("{}/engine/check-engine-ready", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    let response_text = res.text().await?;
    Ok(response_text == "true")
}

async fn generate_and_open_sln(
    url: String,
    open: bool,
    generate: bool,
    client: reqwest::Client,
) -> Result<(), TauriError> {
    let endpoint: String = format!("{url}/project/sln?open={open}&generate={generate}");
    let res = client.post(endpoint).send().await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

pub async fn tray_open_sln(url: String, client: reqwest::Client) -> Result<(), TauriError> {
    let open = true;
    let generate = false;
    generate_and_open_sln(url, open, generate, client).await
}

pub async fn tray_generate_and_open_sln(
    url: String,
    client: reqwest::Client,
) -> Result<(), TauriError> {
    let open = true;
    let generate = true;
    generate_and_open_sln(url, open, generate, client).await
}

#[tauri::command]
pub async fn generate_sln(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let open = false;
    let generate = true;
    generate_and_open_sln(
        state.server_url.clone(),
        open,
        generate,
        state.client.clone(),
    )
    .await
}

#[tauri::command]
pub async fn open_sln(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let open = true;
    let generate = false;
    generate_and_open_sln(
        state.server_url.clone(),
        open,
        generate,
        state.client.clone(),
    )
    .await
}

// engine
#[tauri::command]
pub async fn open_url_for_path(
    state: tauri::State<'_, State>,
    path: String,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/engine/open-url", state.server_url))
        .json(&OpenUrlForPathRequest { path })
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

// Utrace
#[tauri::command]
pub async fn get_utrace_dates(state: tauri::State<'_, State>) -> Result<Vec<String>, TauriError> {
    let res = state
        .client
        .get(format!("{}/utrace/dates", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_recent_utraces(
    state: tauri::State<'_, State>,
    limit: Option<u32>,
    before: Option<String>,
) -> Result<RecentTracesResponse, TauriError> {
    let mut req = state
        .client
        .get(format!("{}/utrace/recent", state.server_url));

    if let Some(limit) = limit {
        req = req.query(&[("limit", limit.to_string())]);
    }
    if let Some(before) = before {
        req = req.query(&[("before", before)]);
    }

    let res = req.send().await?;
    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_utraces_for_date(
    state: tauri::State<'_, State>,
    date: String,
) -> Result<Vec<TraceEntry>, TauriError> {
    let res = state
        .client
        .get(format!("{}/utrace/by-date", state.server_url))
        .query(&[("date", date)])
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn download_utrace(
    state: tauri::State<'_, State>,
    key: String,
    dest_path: String,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/utrace/download", state.server_url))
        .json(&DownloadTraceRequest { key, dest_path })
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

#[tauri::command]
pub async fn open_utrace_in_insights(
    state: tauri::State<'_, State>,
    key: String,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/utrace/open", state.server_url))
        .json(&OpenTraceRequest { key })
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

// logout
#[tauri::command]
pub async fn logout(state: tauri::State<'_, State>) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!("{}/auth/logout", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

// Fleets
#[tauri::command]
pub async fn get_shards(
    state: tauri::State<'_, State>,
) -> Result<Vec<friendshipper::fleets::router::ShardSummary>, TauriError> {
    let res = state
        .client
        .get(format!("{}/fleets/shards", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_shard(
    state: tauri::State<'_, State>,
    name: String,
) -> Result<friendshipper::fleets::router::ShardDetail, TauriError> {
    let res = state
        .client
        .get(format!(
            "{}/fleets/shards/{}",
            state.server_url,
            urlencoding::encode(&name)
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_promotion_plan(
    state: tauri::State<'_, State>,
    shard: String,
    version: String,
) -> Result<friendshipper::fleets::router::PromotionPlan, TauriError> {
    let res = state
        .client
        .get(format!("{}/fleets/promotion-plan", state.server_url))
        .query(&[("shard", shard), ("version", version)])
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_promotions(
    state: tauri::State<'_, State>,
    shard: Option<String>,
    channel: Option<String>,
) -> Result<Vec<fleet_api::Promotion>, TauriError> {
    let mut req = state
        .client
        .get(format!("{}/fleets/promotions", state.server_url));
    if let Some(shard) = shard {
        req = req.query(&[("shard", shard)]);
    }
    if let Some(channel) = channel {
        req = req.query(&[("channel", channel)]);
    }

    let res = req.send().await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn create_promotion(
    state: tauri::State<'_, State>,
    request: friendshipper::fleets::router::CreatePromotionRequest,
) -> Result<fleet_api::Promotion, TauriError> {
    let res = state
        .client
        .post(format!("{}/fleets/promotions", state.server_url))
        .json(&request)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_promoter_name(
    state: tauri::State<'_, State>,
) -> Result<Option<String>, TauriError> {
    let res = state
        .client
        .get(format!("{}/fleets/promoter", state.server_url))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn get_fleet_releases(
    state: tauri::State<'_, State>,
    shard: Option<String>,
) -> Result<Vec<fleet_api::FleetRelease>, TauriError> {
    let mut req = state
        .client
        .get(format!("{}/fleets/releases", state.server_url));
    if let Some(shard) = shard {
        req = req.query(&[("shard", shard)]);
    }

    let res = req.send().await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn set_shard_spec(
    state: tauri::State<'_, State>,
    name: String,
    request: friendshipper::fleets::router::SetShardSpecRequest,
) -> Result<fleet_api::Shard, TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/fleets/shards/{}/spec",
            state.server_url,
            urlencoding::encode(&name)
        ))
        .json(&request)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn warm_fleet_release(
    state: tauri::State<'_, State>,
    request: friendshipper::fleets::router::WarmReleaseRequest,
) -> Result<fleet_api::FleetRelease, TauriError> {
    let res = state
        .client
        .post(format!("{}/fleets/releases", state.server_url))
        .json(&request)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn pin_fleet_release(
    state: tauri::State<'_, State>,
    name: String,
    pinned: bool,
) -> Result<fleet_api::FleetRelease, TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/fleets/releases/{}/pin",
            state.server_url,
            urlencoding::encode(&name)
        ))
        .json(&friendshipper::fleets::router::PinReleaseRequest { pinned })
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn retire_fleet_release(
    state: tauri::State<'_, State>,
    name: String,
    force: bool,
) -> Result<fleet_api::FleetRelease, TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/fleets/releases/{}/retire",
            state.server_url,
            urlencoding::encode(&name)
        ))
        .json(&friendshipper::fleets::router::RetireReleaseRequest { force })
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn set_fleet_release_overrides(
    state: tauri::State<'_, State>,
    name: String,
    request: friendshipper::fleets::router::SetReleaseOverridesRequest,
) -> Result<fleet_api::FleetRelease, TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/fleets/releases/{}/overrides",
            state.server_url,
            urlencoding::encode(&name)
        ))
        .json(&request)
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(res.json().await?)
}

#[tauri::command]
pub async fn cancel_promotion(
    state: tauri::State<'_, State>,
    name: String,
) -> Result<(), TauriError> {
    let res = state
        .client
        .post(format!(
            "{}/fleets/promotions/{}/cancel",
            state.server_url,
            urlencoding::encode(&name)
        ))
        .send()
        .await?;

    if is_error_status(res.status()) {
        return Err(create_tauri_error(res).await);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::server_target;

    #[test]
    fn only_an_agones_server_sends_a_target() {
        assert!(server_target(Some("c".to_string()), None).is_empty());
        assert!(server_target(Some("c".to_string()), Some(false)).is_empty());
        assert_eq!(
            server_target(Some("c".to_string()), Some(true)),
            vec![("agones", "true".to_string()), ("cluster", "c".to_string())]
        );
        assert_eq!(
            server_target(Some(String::new()), Some(true)),
            vec![("agones", "true".to_string())]
        );
    }
}
