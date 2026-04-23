use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use futures::{Stream, StreamExt};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use super::{beta_options, merge_options};
use crate::client::{ClientError, ClientInner, RequestOptions, Result};
use crate::streaming::{get_decoder_factory, SseAdapter};
use crate::types::beta::{
    BetaCursorListParams, BetaDeletedResource, BetaEnvironment, BetaManagedAgentsAgent,
    BetaManagedAgentsCredential, BetaManagedAgentsMemory, BetaManagedAgentsMemoryStore,
    BetaManagedAgentsMemoryVersion, BetaManagedAgentsResource, BetaManagedAgentsSendSessionEvents,
    BetaManagedAgentsSession, BetaManagedAgentsSessionEventUnion,
    BetaManagedAgentsStreamSessionEventsUnion, BetaManagedAgentsVault, BetaMemoryListParams,
    BetaMemoryStoreMemoryParams, BetaMemoryStoreNewParams, BetaMemoryStoreUpdateParams,
    BetaMemoryVersionListParams, BetaNamedResourceParams, BetaPageResponse, BetaQueryParams,
    BetaUserProfile, BetaUserProfileEnrollmentUrl, BetaUserProfileParams,
};

pub const MANAGED_AGENTS_BETA_HEADER: &str = "managed-agents-2026-04-01";
pub const USER_PROFILES_BETA_HEADER: &str = "user-profiles-2026-03-24";

fn options_with_query<P>(
    params: &P,
    betas: &[impl AsRef<str>],
    default_beta: &'static str,
    extra_options: RequestOptions,
) -> Result<RequestOptions>
where
    P: BetaQueryParams + ?Sized,
{
    let options = params.query_pairs().into_iter().fold(
        beta_options(betas, Some(default_beta))?,
        |options, (key, value)| options.with_query(key, value),
    );
    Ok(merge_options(options, extra_options))
}

fn options(
    betas: &[impl AsRef<str>],
    default_beta: &'static str,
    extra_options: RequestOptions,
) -> Result<RequestOptions> {
    Ok(merge_options(
        beta_options(betas, Some(default_beta))?,
        extra_options,
    ))
}

fn require_id(name: &'static str, value: &str) -> Result<()> {
    if value.is_empty() {
        return Err(ClientError::InvalidRequest(format!(
            "missing required {name} parameter"
        )));
    }
    Ok(())
}

async fn post_json<B, T>(
    client: &ClientInner,
    path: &str,
    body: &B,
    options: RequestOptions,
) -> Result<T>
where
    B: Serialize + ?Sized,
    T: DeserializeOwned,
{
    let body = serde_json::to_value(body).map_err(ClientError::Serialization)?;
    client
        .request_json(
            reqwest::Method::POST,
            path,
            Some(body),
            options,
            Some("application/json"),
        )
        .await
}

async fn get_json<T>(client: &ClientInner, path: &str, options: RequestOptions) -> Result<T>
where
    T: DeserializeOwned,
{
    client
        .request_json(
            reqwest::Method::GET,
            path,
            None,
            options,
            Some("application/json"),
        )
        .await
}

async fn delete_json<T>(client: &ClientInner, path: &str, options: RequestOptions) -> Result<T>
where
    T: DeserializeOwned,
{
    client
        .request_json(
            reqwest::Method::DELETE,
            path,
            None,
            options,
            Some("application/json"),
        )
        .await
}

macro_rules! top_level_service {
    (
        $service:ident,
        $typed:ty,
        $path:literal,
        $id_name:literal,
        $default_beta:expr
        $(, delete: $deleted:ty)?
    ) => {
        #[derive(Clone)]
        pub struct $service {
            client: Arc<ClientInner>,
        }

        impl $service {
            pub(crate) fn new(client: Arc<ClientInner>) -> Self {
                Self { client }
            }

            pub async fn create<B, T>(&self, params: &B, betas: &[impl AsRef<str>]) -> Result<T>
            where
                B: Serialize + ?Sized,
                T: DeserializeOwned,
            {
                self.create_with_options(params, betas, RequestOptions::new())
                    .await
            }

            pub async fn create_with_options<B, T>(
                &self,
                params: &B,
                betas: &[impl AsRef<str>],
                extra_options: RequestOptions,
            ) -> Result<T>
            where
                B: Serialize + ?Sized,
                T: DeserializeOwned,
            {
                post_json(
                    &self.client,
                    $path,
                    params,
                    options(betas, $default_beta, extra_options)?,
                )
                .await
            }

            pub async fn create_typed(
                &self,
                params: &BetaNamedResourceParams,
                betas: &[impl AsRef<str>],
            ) -> Result<$typed> {
                self.create(params, betas).await
            }

            pub async fn get<T>(&self, id: impl AsRef<str>, betas: &[impl AsRef<str>]) -> Result<T>
            where
                T: DeserializeOwned,
            {
                self.get_with_options(id, betas, RequestOptions::new())
                    .await
            }

            pub async fn get_with_options<T>(
                &self,
                id: impl AsRef<str>,
                betas: &[impl AsRef<str>],
                extra_options: RequestOptions,
            ) -> Result<T>
            where
                T: DeserializeOwned,
            {
                require_id($id_name, id.as_ref())?;
                let path = format!("{}/{}", $path, id.as_ref());
                get_json(
                    &self.client,
                    &path,
                    options(betas, $default_beta, extra_options)?,
                )
                .await
            }

            pub async fn update<B, T>(
                &self,
                id: impl AsRef<str>,
                params: &B,
                betas: &[impl AsRef<str>],
            ) -> Result<T>
            where
                B: Serialize + ?Sized,
                T: DeserializeOwned,
            {
                self.update_with_options(id, params, betas, RequestOptions::new())
                    .await
            }

            pub async fn update_with_options<B, T>(
                &self,
                id: impl AsRef<str>,
                params: &B,
                betas: &[impl AsRef<str>],
                extra_options: RequestOptions,
            ) -> Result<T>
            where
                B: Serialize + ?Sized,
                T: DeserializeOwned,
            {
                require_id($id_name, id.as_ref())?;
                let path = format!("{}/{}", $path, id.as_ref());
                post_json(
                    &self.client,
                    &path,
                    params,
                    options(betas, $default_beta, extra_options)?,
                )
                .await
            }

            pub async fn list<T>(&self, betas: &[impl AsRef<str>]) -> Result<T>
            where
                T: DeserializeOwned,
            {
                self.list_with_params(&BetaCursorListParams::new(), betas)
                    .await
            }

            pub async fn list_with_params<P, T>(
                &self,
                params: &P,
                betas: &[impl AsRef<str>],
            ) -> Result<T>
            where
                P: BetaQueryParams + ?Sized,
                T: DeserializeOwned,
            {
                self.list_with_params_and_options(params, betas, RequestOptions::new())
                    .await
            }

            pub async fn list_with_params_and_options<P, T>(
                &self,
                params: &P,
                betas: &[impl AsRef<str>],
                extra_options: RequestOptions,
            ) -> Result<T>
            where
                P: BetaQueryParams + ?Sized,
                T: DeserializeOwned,
            {
                get_json(
                    &self.client,
                    $path,
                    options_with_query(params, betas, $default_beta, extra_options)?,
                )
                .await
            }

            pub async fn list_typed(
                &self,
                params: &BetaCursorListParams,
                betas: &[impl AsRef<str>],
            ) -> Result<BetaPageResponse<$typed>> {
                self.list_with_params(params, betas).await
            }

            $(
                pub async fn delete<T>(
                    &self,
                    id: impl AsRef<str>,
                    betas: &[impl AsRef<str>],
                ) -> Result<T>
                where
                    T: DeserializeOwned,
                {
                    self.delete_with_options(id, betas, RequestOptions::new())
                        .await
                }

                pub async fn delete_with_options<T>(
                    &self,
                    id: impl AsRef<str>,
                    betas: &[impl AsRef<str>],
                    extra_options: RequestOptions,
                ) -> Result<T>
                where
                    T: DeserializeOwned,
                {
                    require_id($id_name, id.as_ref())?;
                    let path = format!("{}/{}", $path, id.as_ref());
                    delete_json(
                        &self.client,
                        &path,
                        options(betas, $default_beta, extra_options)?,
                    )
                    .await
                }

                pub async fn delete_typed(
                    &self,
                    id: impl AsRef<str>,
                    betas: &[impl AsRef<str>],
                ) -> Result<$deleted> {
                    self.delete(id, betas).await
                }
            )?

            pub async fn archive<T>(
                &self,
                id: impl AsRef<str>,
                betas: &[impl AsRef<str>],
            ) -> Result<T>
            where
                T: DeserializeOwned,
            {
                self.archive_with_options(id, betas, RequestOptions::new())
                    .await
            }

            pub async fn archive_with_options<T>(
                &self,
                id: impl AsRef<str>,
                betas: &[impl AsRef<str>],
                extra_options: RequestOptions,
            ) -> Result<T>
            where
                T: DeserializeOwned,
            {
                require_id($id_name, id.as_ref())?;
                let path = format!("{}/{}/archive", $path, id.as_ref());
                post_json(
                    &self.client,
                    &path,
                    &Value::Object(Default::default()),
                    options(betas, $default_beta, extra_options)?,
                )
                .await
            }
        }
    };
}

top_level_service!(
    BetaAgentService,
    BetaManagedAgentsAgent,
    "v1/agents",
    "agent_id",
    MANAGED_AGENTS_BETA_HEADER
);

top_level_service!(
    BetaEnvironmentService,
    BetaEnvironment,
    "v1/environments",
    "environment_id",
    MANAGED_AGENTS_BETA_HEADER,
    delete: BetaDeletedResource
);

top_level_service!(
    BetaVaultServiceBase,
    BetaManagedAgentsVault,
    "v1/vaults",
    "vault_id",
    MANAGED_AGENTS_BETA_HEADER,
    delete: BetaDeletedResource
);

#[derive(Clone)]
pub struct BetaAgentVersionService {
    client: Arc<ClientInner>,
}

impl BetaAgentVersionService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn list<T>(
        &self,
        agent_id: impl AsRef<str>,
        params: &impl BetaQueryParams,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        require_id("agent_id", agent_id.as_ref())?;
        let path = format!("v1/agents/{}/versions", agent_id.as_ref());
        get_json(
            &self.client,
            &path,
            options_with_query(
                params,
                betas,
                MANAGED_AGENTS_BETA_HEADER,
                RequestOptions::new(),
            )?,
        )
        .await
    }
}

#[derive(Clone)]
pub struct BetaAgentServiceWithVersions {
    base: BetaAgentService,
    pub versions: BetaAgentVersionService,
}

impl BetaAgentServiceWithVersions {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self {
            base: BetaAgentService::new(client.clone()),
            versions: BetaAgentVersionService::new(client),
        }
    }
}

impl std::ops::Deref for BetaAgentServiceWithVersions {
    type Target = BetaAgentService;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

#[derive(Clone)]
pub struct BetaVaultService {
    base: BetaVaultServiceBase,
    pub credentials: BetaVaultCredentialService,
}

impl BetaVaultService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self {
            base: BetaVaultServiceBase::new(client.clone()),
            credentials: BetaVaultCredentialService::new(client),
        }
    }
}

impl std::ops::Deref for BetaVaultService {
    type Target = BetaVaultServiceBase;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

#[derive(Clone)]
pub struct BetaVaultCredentialService {
    client: Arc<ClientInner>,
}

impl BetaVaultCredentialService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn create<B, T>(
        &self,
        vault_id: impl AsRef<str>,
        params: &B,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        require_id("vault_id", vault_id.as_ref())?;
        let path = format!("v1/vaults/{}/credentials", vault_id.as_ref());
        post_json(
            &self.client,
            &path,
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn get<T>(
        &self,
        vault_id: impl AsRef<str>,
        credential_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        require_id("vault_id", vault_id.as_ref())?;
        require_id("credential_id", credential_id.as_ref())?;
        let path = format!(
            "v1/vaults/{}/credentials/{}",
            vault_id.as_ref(),
            credential_id.as_ref()
        );
        get_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn update<B, T>(
        &self,
        vault_id: impl AsRef<str>,
        credential_id: impl AsRef<str>,
        params: &B,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        require_id("vault_id", vault_id.as_ref())?;
        require_id("credential_id", credential_id.as_ref())?;
        let path = format!(
            "v1/vaults/{}/credentials/{}",
            vault_id.as_ref(),
            credential_id.as_ref()
        );
        post_json(
            &self.client,
            &path,
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn list<T>(
        &self,
        vault_id: impl AsRef<str>,
        params: &impl BetaQueryParams,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        require_id("vault_id", vault_id.as_ref())?;
        let path = format!("v1/vaults/{}/credentials", vault_id.as_ref());
        get_json(
            &self.client,
            &path,
            options_with_query(
                params,
                betas,
                MANAGED_AGENTS_BETA_HEADER,
                RequestOptions::new(),
            )?,
        )
        .await
    }

    pub async fn delete<T>(
        &self,
        vault_id: impl AsRef<str>,
        credential_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        require_id("vault_id", vault_id.as_ref())?;
        require_id("credential_id", credential_id.as_ref())?;
        let path = format!(
            "v1/vaults/{}/credentials/{}",
            vault_id.as_ref(),
            credential_id.as_ref()
        );
        delete_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn archive<T>(
        &self,
        vault_id: impl AsRef<str>,
        credential_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        require_id("vault_id", vault_id.as_ref())?;
        require_id("credential_id", credential_id.as_ref())?;
        let path = format!(
            "v1/vaults/{}/credentials/{}/archive",
            vault_id.as_ref(),
            credential_id.as_ref()
        );
        post_json(
            &self.client,
            &path,
            &Value::Object(Default::default()),
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn get_typed(
        &self,
        vault_id: impl AsRef<str>,
        credential_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsCredential> {
        self.get(vault_id, credential_id, betas).await
    }
}

#[derive(Clone)]
pub struct BetaMemoryStoreService {
    client: Arc<ClientInner>,
    pub memories: BetaMemoryStoreMemoryService,
    pub memory_versions: BetaMemoryStoreMemoryVersionService,
}

impl BetaMemoryStoreService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self {
            memories: BetaMemoryStoreMemoryService::new(client.clone()),
            memory_versions: BetaMemoryStoreMemoryVersionService::new(client.clone()),
            client,
        }
    }

    pub async fn create(
        &self,
        params: &BetaMemoryStoreNewParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsMemoryStore> {
        post_json(
            &self.client,
            "v1/memory_stores",
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn get(
        &self,
        memory_store_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsMemoryStore> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        let path = format!("v1/memory_stores/{}", memory_store_id.as_ref());
        get_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn update(
        &self,
        memory_store_id: impl AsRef<str>,
        params: &BetaMemoryStoreUpdateParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsMemoryStore> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        let path = format!("v1/memory_stores/{}", memory_store_id.as_ref());
        post_json(
            &self.client,
            &path,
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn list(
        &self,
        params: &BetaCursorListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaPageResponse<BetaManagedAgentsMemoryStore>> {
        get_json(
            &self.client,
            "v1/memory_stores",
            options_with_query(
                params,
                betas,
                MANAGED_AGENTS_BETA_HEADER,
                RequestOptions::new(),
            )?,
        )
        .await
    }

    pub async fn delete(
        &self,
        memory_store_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaDeletedResource> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        let path = format!("v1/memory_stores/{}", memory_store_id.as_ref());
        delete_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn archive(
        &self,
        memory_store_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsMemoryStore> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        let path = format!("v1/memory_stores/{}/archive", memory_store_id.as_ref());
        post_json(
            &self.client,
            &path,
            &Value::Object(Default::default()),
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }
}

#[derive(Clone)]
pub struct BetaMemoryStoreMemoryService {
    client: Arc<ClientInner>,
}

impl BetaMemoryStoreMemoryService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn create(
        &self,
        memory_store_id: impl AsRef<str>,
        params: &BetaMemoryStoreMemoryParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsMemory> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        let path = format!("v1/memory_stores/{}/memories", memory_store_id.as_ref());
        let mut extra = RequestOptions::new();
        if let Some(view) = params.view.as_deref() {
            extra = extra.with_query("view", view);
        }
        post_json(
            &self.client,
            &path,
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, extra)?,
        )
        .await
    }

    pub async fn get(
        &self,
        memory_store_id: impl AsRef<str>,
        memory_id: impl AsRef<str>,
        view: Option<&str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsMemory> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        require_id("memory_id", memory_id.as_ref())?;
        let path = format!(
            "v1/memory_stores/{}/memories/{}",
            memory_store_id.as_ref(),
            memory_id.as_ref()
        );
        let mut extra = RequestOptions::new();
        if let Some(view) = view {
            extra = extra.with_query("view", view);
        }
        get_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, extra)?,
        )
        .await
    }

    pub async fn update(
        &self,
        memory_store_id: impl AsRef<str>,
        memory_id: impl AsRef<str>,
        params: &BetaMemoryStoreMemoryParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsMemory> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        require_id("memory_id", memory_id.as_ref())?;
        let path = format!(
            "v1/memory_stores/{}/memories/{}",
            memory_store_id.as_ref(),
            memory_id.as_ref()
        );
        let mut extra = RequestOptions::new();
        if let Some(view) = params.view.as_deref() {
            extra = extra.with_query("view", view);
        }
        post_json(
            &self.client,
            &path,
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, extra)?,
        )
        .await
    }

    pub async fn list(
        &self,
        memory_store_id: impl AsRef<str>,
        params: &BetaMemoryListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaPageResponse<BetaManagedAgentsMemory>> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        let path = format!("v1/memory_stores/{}/memories", memory_store_id.as_ref());
        get_json(
            &self.client,
            &path,
            options_with_query(
                params,
                betas,
                MANAGED_AGENTS_BETA_HEADER,
                RequestOptions::new(),
            )?,
        )
        .await
    }

    pub async fn delete(
        &self,
        memory_store_id: impl AsRef<str>,
        memory_id: impl AsRef<str>,
        expected_content_sha256: Option<&str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaDeletedResource> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        require_id("memory_id", memory_id.as_ref())?;
        let path = format!(
            "v1/memory_stores/{}/memories/{}",
            memory_store_id.as_ref(),
            memory_id.as_ref()
        );
        let mut extra = RequestOptions::new();
        if let Some(expected) = expected_content_sha256 {
            extra = extra.with_query("expected_content_sha256", expected);
        }
        delete_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, extra)?,
        )
        .await
    }
}

#[derive(Clone)]
pub struct BetaMemoryStoreMemoryVersionService {
    client: Arc<ClientInner>,
}

impl BetaMemoryStoreMemoryVersionService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn get(
        &self,
        memory_store_id: impl AsRef<str>,
        memory_version_id: impl AsRef<str>,
        view: Option<&str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsMemoryVersion> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        require_id("memory_version_id", memory_version_id.as_ref())?;
        let path = format!(
            "v1/memory_stores/{}/memory_versions/{}",
            memory_store_id.as_ref(),
            memory_version_id.as_ref()
        );
        let mut extra = RequestOptions::new();
        if let Some(view) = view {
            extra = extra.with_query("view", view);
        }
        get_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, extra)?,
        )
        .await
    }

    pub async fn list(
        &self,
        memory_store_id: impl AsRef<str>,
        params: &BetaMemoryVersionListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaPageResponse<BetaManagedAgentsMemoryVersion>> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        let path = format!(
            "v1/memory_stores/{}/memory_versions",
            memory_store_id.as_ref()
        );
        get_json(
            &self.client,
            &path,
            options_with_query(
                params,
                betas,
                MANAGED_AGENTS_BETA_HEADER,
                RequestOptions::new(),
            )?,
        )
        .await
    }

    pub async fn redact(
        &self,
        memory_store_id: impl AsRef<str>,
        memory_version_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsMemoryVersion> {
        require_id("memory_store_id", memory_store_id.as_ref())?;
        require_id("memory_version_id", memory_version_id.as_ref())?;
        let path = format!(
            "v1/memory_stores/{}/memory_versions/{}/redact",
            memory_store_id.as_ref(),
            memory_version_id.as_ref()
        );
        post_json(
            &self.client,
            &path,
            &Value::Object(Default::default()),
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }
}

#[derive(Clone)]
pub struct BetaSessionService {
    client: Arc<ClientInner>,
    pub events: BetaSessionEventService,
    pub resources: BetaSessionResourceService,
}

impl BetaSessionService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self {
            events: BetaSessionEventService::new(client.clone()),
            resources: BetaSessionResourceService::new(client.clone()),
            client,
        }
    }

    pub async fn create<B, T>(&self, params: &B, betas: &[impl AsRef<str>]) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        post_json(
            &self.client,
            "v1/sessions",
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn create_typed<B>(
        &self,
        params: &B,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsSession>
    where
        B: Serialize + ?Sized,
    {
        self.create(params, betas).await
    }

    pub async fn get<T>(&self, session_id: impl AsRef<str>, betas: &[impl AsRef<str>]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        require_id("session_id", session_id.as_ref())?;
        let path = format!("v1/sessions/{}", session_id.as_ref());
        get_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn update<B, T>(
        &self,
        session_id: impl AsRef<str>,
        params: &B,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        require_id("session_id", session_id.as_ref())?;
        let path = format!("v1/sessions/{}", session_id.as_ref());
        post_json(
            &self.client,
            &path,
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn list<T>(
        &self,
        params: &impl BetaQueryParams,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        get_json(
            &self.client,
            "v1/sessions",
            options_with_query(
                params,
                betas,
                MANAGED_AGENTS_BETA_HEADER,
                RequestOptions::new(),
            )?,
        )
        .await
    }

    pub async fn delete<T>(
        &self,
        session_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        require_id("session_id", session_id.as_ref())?;
        let path = format!("v1/sessions/{}", session_id.as_ref());
        delete_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn archive<T>(
        &self,
        session_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        require_id("session_id", session_id.as_ref())?;
        let path = format!("v1/sessions/{}/archive", session_id.as_ref());
        post_json(
            &self.client,
            &path,
            &Value::Object(Default::default()),
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }
}

#[derive(Clone)]
pub struct BetaSessionEventService {
    client: Arc<ClientInner>,
}

impl BetaSessionEventService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn list<T>(
        &self,
        session_id: impl AsRef<str>,
        params: &impl BetaQueryParams,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        require_id("session_id", session_id.as_ref())?;
        let path = format!("v1/sessions/{}/events", session_id.as_ref());
        get_json(
            &self.client,
            &path,
            options_with_query(
                params,
                betas,
                MANAGED_AGENTS_BETA_HEADER,
                RequestOptions::new(),
            )?,
        )
        .await
    }

    pub async fn list_typed(
        &self,
        session_id: impl AsRef<str>,
        params: &impl BetaQueryParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaPageResponse<BetaManagedAgentsSessionEventUnion>> {
        self.list(session_id, params, betas).await
    }

    pub async fn send<B, T>(
        &self,
        session_id: impl AsRef<str>,
        params: &B,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        require_id("session_id", session_id.as_ref())?;
        let path = format!("v1/sessions/{}/events", session_id.as_ref());
        post_json(
            &self.client,
            &path,
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn send_typed<B>(
        &self,
        session_id: impl AsRef<str>,
        params: &B,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsSendSessionEvents>
    where
        B: Serialize + ?Sized,
    {
        self.send(session_id, params, betas).await
    }

    pub async fn stream(
        &self,
        session_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<
        Pin<Box<dyn Stream<Item = std::result::Result<Value, crate::streaming::SseError>> + Send>>,
    > {
        self.stream_as(session_id, betas).await
    }

    pub async fn stream_typed(
        &self,
        session_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<
        Pin<
            Box<
                dyn Stream<
                        Item = std::result::Result<
                            BetaManagedAgentsStreamSessionEventsUnion,
                            crate::streaming::SseError,
                        >,
                    > + Send,
            >,
        >,
    > {
        self.stream_as(session_id, betas).await
    }

    async fn stream_as<T>(
        &self,
        session_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<
        Pin<Box<dyn Stream<Item = std::result::Result<T, crate::streaming::SseError>> + Send>>,
    >
    where
        T: DeserializeOwned + Send + 'static,
    {
        require_id("session_id", session_id.as_ref())?;
        let path = format!("v1/sessions/{}/events/stream", session_id.as_ref());
        let response = self
            .client
            .request_raw(
                reqwest::Method::GET,
                &path,
                None,
                options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
                Some("text/event-stream"),
            )
            .await?;
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .unwrap_or_default()
            .to_owned();
        if let Some(factory) = get_decoder_factory(&content_type) {
            let stream = factory(response).map(|item| {
                item.and_then(|data| {
                    serde_json::from_str::<T>(&data).map_err(crate::streaming::SseError::Json)
                })
            });
            return Ok(Box::pin(stream));
        }
        let line_stream = BytesToLines::new(response.bytes_stream());
        Ok(Box::pin(SseAdapter::new(line_stream).into_json::<T>()))
    }
}

struct BytesToLines<S> {
    source: S,
    buffer: String,
    done: bool,
}

impl<S> BytesToLines<S> {
    fn new(source: S) -> Self {
        Self {
            source,
            buffer: String::new(),
            done: false,
        }
    }
}

impl<S> Unpin for BytesToLines<S> where S: Unpin {}

impl<S, E> Stream for BytesToLines<S>
where
    S: Stream<Item = std::result::Result<bytes::Bytes, E>> + Unpin,
    E: std::fmt::Display,
{
    type Item = std::result::Result<String, String>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if let Some(newline) = this.buffer.find('\n') {
                let line = this.buffer[..newline].to_string();
                this.buffer.drain(..=newline);
                return Poll::Ready(Some(Ok(line)));
            }

            if this.done {
                if this.buffer.is_empty() {
                    return Poll::Ready(None);
                }
                let line = std::mem::take(&mut this.buffer);
                return Poll::Ready(Some(Ok(line)));
            }

            match Pin::new(&mut this.source).poll_next(cx) {
                Poll::Ready(Some(Ok(bytes))) => {
                    let text = String::from_utf8_lossy(&bytes);
                    this.buffer.push_str(&text);
                }
                Poll::Ready(Some(Err(err))) => {
                    this.done = true;
                    return Poll::Ready(Some(Err(err.to_string())));
                }
                Poll::Ready(None) => {
                    this.done = true;
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

#[derive(Clone)]
pub struct BetaSessionResourceService {
    client: Arc<ClientInner>,
}

impl BetaSessionResourceService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn get(
        &self,
        session_id: impl AsRef<str>,
        resource_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsResource> {
        require_id("session_id", session_id.as_ref())?;
        require_id("resource_id", resource_id.as_ref())?;
        let path = format!(
            "v1/sessions/{}/resources/{}",
            session_id.as_ref(),
            resource_id.as_ref()
        );
        get_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn update<B>(
        &self,
        session_id: impl AsRef<str>,
        resource_id: impl AsRef<str>,
        params: &B,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsResource>
    where
        B: Serialize + ?Sized,
    {
        require_id("session_id", session_id.as_ref())?;
        require_id("resource_id", resource_id.as_ref())?;
        let path = format!(
            "v1/sessions/{}/resources/{}",
            session_id.as_ref(),
            resource_id.as_ref()
        );
        post_json(
            &self.client,
            &path,
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn list(
        &self,
        session_id: impl AsRef<str>,
        params: &impl BetaQueryParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaPageResponse<BetaManagedAgentsResource>> {
        require_id("session_id", session_id.as_ref())?;
        let path = format!("v1/sessions/{}/resources", session_id.as_ref());
        get_json(
            &self.client,
            &path,
            options_with_query(
                params,
                betas,
                MANAGED_AGENTS_BETA_HEADER,
                RequestOptions::new(),
            )?,
        )
        .await
    }

    pub async fn delete(
        &self,
        session_id: impl AsRef<str>,
        resource_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaDeletedResource> {
        require_id("session_id", session_id.as_ref())?;
        require_id("resource_id", resource_id.as_ref())?;
        let path = format!(
            "v1/sessions/{}/resources/{}",
            session_id.as_ref(),
            resource_id.as_ref()
        );
        delete_json(
            &self.client,
            &path,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn add<B>(
        &self,
        session_id: impl AsRef<str>,
        params: &B,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaManagedAgentsResource>
    where
        B: Serialize + ?Sized,
    {
        require_id("session_id", session_id.as_ref())?;
        let path = format!("v1/sessions/{}/resources", session_id.as_ref());
        post_json(
            &self.client,
            &path,
            params,
            options(betas, MANAGED_AGENTS_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }
}

#[derive(Clone)]
pub struct BetaUserProfileService {
    client: Arc<ClientInner>,
}

impl BetaUserProfileService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn create(
        &self,
        params: &BetaUserProfileParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaUserProfile> {
        post_json(
            &self.client,
            "v1/user_profiles",
            params,
            options(betas, USER_PROFILES_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn get(
        &self,
        user_profile_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaUserProfile> {
        require_id("user_profile_id", user_profile_id.as_ref())?;
        let path = format!("v1/user_profiles/{}", user_profile_id.as_ref());
        get_json(
            &self.client,
            &path,
            options(betas, USER_PROFILES_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn update(
        &self,
        user_profile_id: impl AsRef<str>,
        params: &BetaUserProfileParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaUserProfile> {
        require_id("user_profile_id", user_profile_id.as_ref())?;
        let path = format!("v1/user_profiles/{}", user_profile_id.as_ref());
        post_json(
            &self.client,
            &path,
            params,
            options(betas, USER_PROFILES_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }

    pub async fn list(
        &self,
        params: &BetaCursorListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaPageResponse<BetaUserProfile>> {
        get_json(
            &self.client,
            "v1/user_profiles",
            options_with_query(
                params,
                betas,
                USER_PROFILES_BETA_HEADER,
                RequestOptions::new(),
            )?,
        )
        .await
    }

    pub async fn create_enrollment_url(
        &self,
        user_profile_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaUserProfileEnrollmentUrl> {
        require_id("user_profile_id", user_profile_id.as_ref())?;
        let path = format!(
            "v1/user_profiles/{}/enrollment_url",
            user_profile_id.as_ref()
        );
        post_json(
            &self.client,
            &path,
            &Value::Object(Default::default()),
            options(betas, USER_PROFILES_BETA_HEADER, RequestOptions::new())?,
        )
        .await
    }
}
