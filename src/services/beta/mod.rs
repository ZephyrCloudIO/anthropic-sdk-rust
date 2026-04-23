mod batches;
mod files;
mod managed;
mod messages;
mod models;
mod skill_versions;
mod skills;

use std::sync::Arc;

pub use batches::BetaMessageBatchService;
pub use files::BetaFileService;
pub use managed::{
    BetaAgentServiceWithVersions as BetaAgentService, BetaEnvironmentService,
    BetaMemoryStoreService, BetaSessionService, BetaUserProfileService, BetaVaultService,
    MANAGED_AGENTS_BETA_HEADER, USER_PROFILES_BETA_HEADER,
};
pub use messages::BetaMessageService;
pub use models::BetaModelService;
pub use skill_versions::BetaSkillVersionService;
pub use skills::BetaSkillService;

use crate::client::{ClientInner, RequestOptions, Result};

pub const MESSAGE_BATCHES_BETA_HEADER: &str = "message-batches-2024-09-24";
pub const FILES_BETA_HEADER: &str = "files-api-2025-04-14";
pub const SKILLS_BETA_HEADER: &str = "skills-2025-10-02";
pub const OUTPUT_300K_BETA_HEADER: &str = "output-300k-2026-03-24";
pub const ADVISOR_TOOL_BETA_HEADER: &str = "advisor-tool-2026-03-01";

#[derive(Clone)]
pub struct BetaService {
    pub models: BetaModelService,
    pub messages: BetaMessageService,
    pub batches: BetaMessageBatchService,
    pub files: BetaFileService,
    pub skills: BetaSkillService,
    pub agents: BetaAgentService,
    pub environments: BetaEnvironmentService,
    pub sessions: BetaSessionService,
    pub vaults: BetaVaultService,
    pub memory_stores: BetaMemoryStoreService,
    pub user_profiles: BetaUserProfileService,
}

impl BetaService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self {
            models: BetaModelService::new(client.clone()),
            messages: BetaMessageService::new(client.clone()),
            batches: BetaMessageBatchService::new(client.clone()),
            files: BetaFileService::new(client.clone()),
            skills: BetaSkillService::new(client.clone()),
            agents: BetaAgentService::new(client.clone()),
            environments: BetaEnvironmentService::new(client.clone()),
            sessions: BetaSessionService::new(client.clone()),
            vaults: BetaVaultService::new(client.clone()),
            memory_stores: BetaMemoryStoreService::new(client.clone()),
            user_profiles: BetaUserProfileService::new(client),
        }
    }
}

fn beta_options(
    betas: &[impl AsRef<str>],
    default_beta: Option<&'static str>,
) -> Result<RequestOptions> {
    let mut options = RequestOptions::new().with_beta_flag();
    if let Some(default_beta) = default_beta {
        options = options.with_beta_header(default_beta)?;
    }
    for beta in betas {
        options = options.with_beta_header(beta.as_ref())?;
    }
    Ok(options)
}

/// Merge user-provided `extra` options on top of `base` options.
///
/// Headers and query params from `extra` are appended (headers with the same
/// name will override). Timeout from `extra` takes precedence when present.
fn merge_options(mut base: RequestOptions, extra: RequestOptions) -> RequestOptions {
    base.headers.extend(extra.headers);
    base.query.extend(extra.query);
    base.removed_headers.extend(extra.removed_headers);
    base.removed_query.extend(extra.removed_query);
    if extra.timeout.is_some() {
        base.timeout = extra.timeout;
    }
    base
}
