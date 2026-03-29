mod batches;
mod files;
mod messages;
mod models;
mod skill_versions;
mod skills;

use std::sync::Arc;

pub use batches::BetaMessageBatchService;
pub use files::BetaFileService;
pub use messages::BetaMessageService;
pub use models::BetaModelService;
pub use skill_versions::BetaSkillVersionService;
pub use skills::BetaSkillService;

use crate::client::{ClientInner, RequestOptions, Result};

const MESSAGE_BATCHES_BETA_HEADER: &str = "message-batches-2024-09-24";
const FILES_BETA_HEADER: &str = "files-api-2025-04-14";
const SKILLS_BETA_HEADER: &str = "skills-2025-10-02";

#[derive(Clone)]
pub struct BetaService {
    pub models: BetaModelService,
    pub messages: BetaMessageService,
    pub batches: BetaMessageBatchService,
    pub files: BetaFileService,
    pub skills: BetaSkillService,
}

impl BetaService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self {
            models: BetaModelService::new(client.clone()),
            messages: BetaMessageService::new(client.clone()),
            batches: BetaMessageBatchService::new(client.clone()),
            files: BetaFileService::new(client.clone()),
            skills: BetaSkillService::new(client),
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
