use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use warp_multi_agent_api as api;
use warpui_core::{Entity, ModelContext, SingletonEntity};
use warpui_extras::secure_storage::{self, AppContextExt};

pub use crate::aws_credentials::{AwsCredentials, AwsCredentialsState};

const SECURE_STORAGE_KEY: &str = "AiApiKeys";
pub const AI_GATEWAY_BASE_URL: &str = "https://ai-gateway.vercel.sh/v1";
pub const AI_GATEWAY_ENDPOINT_NAME: &str = "Vercel AI Gateway";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AiGatewayModel {
    pub display_name: &'static str,
    pub slug: &'static str,
    pub config_key: &'static str,
    match_patterns: &'static [&'static str],
}

pub const AI_GATEWAY_MODEL_CONFIG_KEY_PREFIX: &str = "ai-gateway:";

pub const AI_GATEWAY_MODELS: &[AiGatewayModel] = &[
    AiGatewayModel {
        display_name: "claude 5 fable",
        slug: "anthropic/claude-fable-5",
        config_key: "ai-gateway:anthropic/claude-fable-5",
        match_patterns: &["claude5fable", "claudefable5"],
    },
    AiGatewayModel {
        display_name: "claude 4.8 opus",
        slug: "anthropic/claude-opus-4.8",
        config_key: "ai-gateway:anthropic/claude-opus-4.8",
        match_patterns: &["claude48opus", "claudeopus48"],
    },
    AiGatewayModel {
        display_name: "claude 4.7 opus",
        slug: "anthropic/claude-opus-4.7",
        config_key: "ai-gateway:anthropic/claude-opus-4.7",
        match_patterns: &["claude47opus", "claudeopus47"],
    },
    AiGatewayModel {
        display_name: "claude 4.6 opus",
        slug: "anthropic/claude-opus-4.6",
        config_key: "ai-gateway:anthropic/claude-opus-4.6",
        match_patterns: &["claude46opus", "claudeopus46"],
    },
    AiGatewayModel {
        display_name: "claude 4.6 sonnet",
        slug: "anthropic/claude-sonnet-4.6",
        config_key: "ai-gateway:anthropic/claude-sonnet-4.6",
        match_patterns: &["claude46sonnet", "claudesonnet46"],
    },
    AiGatewayModel {
        display_name: "claude 4.5 opus",
        slug: "anthropic/claude-opus-4.5",
        config_key: "ai-gateway:anthropic/claude-opus-4.5",
        match_patterns: &["claude45opus", "claudeopus45"],
    },
    AiGatewayModel {
        display_name: "claude 4.5 sonnet",
        slug: "anthropic/claude-sonnet-4.5",
        config_key: "ai-gateway:anthropic/claude-sonnet-4.5",
        match_patterns: &["claude45sonnet", "claudesonnet45"],
    },
    AiGatewayModel {
        display_name: "gpt-5.5",
        slug: "openai/gpt-5.5",
        config_key: "ai-gateway:openai/gpt-5.5",
        match_patterns: &["gpt55"],
    },
    AiGatewayModel {
        display_name: "gpt-5.4",
        slug: "openai/gpt-5.4",
        config_key: "ai-gateway:openai/gpt-5.4",
        match_patterns: &["gpt54"],
    },
    AiGatewayModel {
        display_name: "gpt-5.2 pro",
        slug: "openai/gpt-5.2-pro",
        config_key: "ai-gateway:openai/gpt-5.2-pro",
        match_patterns: &["gpt52pro"],
    },
    AiGatewayModel {
        display_name: "gpt-5.2 chat",
        slug: "openai/gpt-5.2-chat",
        config_key: "ai-gateway:openai/gpt-5.2-chat",
        match_patterns: &["gpt52chat"],
    },
    AiGatewayModel {
        display_name: "gpt-5.2 codex",
        slug: "openai/gpt-5.2-codex",
        config_key: "ai-gateway:openai/gpt-5.2-codex",
        match_patterns: &["gpt52codex"],
    },
    AiGatewayModel {
        display_name: "gpt-5.2",
        slug: "openai/gpt-5.2",
        config_key: "ai-gateway:openai/gpt-5.2",
        match_patterns: &["gpt52"],
    },
    AiGatewayModel {
        display_name: "gemini 3.1 pro",
        slug: "google/gemini-3.1-pro-preview",
        config_key: "ai-gateway:google/gemini-3.1-pro-preview",
        match_patterns: &["gemini31pro"],
    },
    AiGatewayModel {
        display_name: "gemini 3.5 flash",
        slug: "google/gemini-3.5-flash",
        config_key: "ai-gateway:google/gemini-3.5-flash",
        match_patterns: &["gemini35flash"],
    },
    AiGatewayModel {
        display_name: "deepseek v4 pro",
        slug: "deepseek/deepseek-v4-pro",
        config_key: "ai-gateway:deepseek/deepseek-v4-pro",
        match_patterns: &["deepseekv4pro"],
    },
    AiGatewayModel {
        display_name: "deepseek v4 flash",
        slug: "deepseek/deepseek-v4-flash",
        config_key: "ai-gateway:deepseek/deepseek-v4-flash",
        match_patterns: &["deepseekv4flash"],
    },
    AiGatewayModel {
        display_name: "glm 5.1",
        slug: "zai/glm-5.1",
        config_key: "ai-gateway:zai/glm-5.1",
        match_patterns: &["glm51"],
    },
];

pub fn ai_gateway_model_for_config_key(config_key: &str) -> Option<&'static AiGatewayModel> {
    AI_GATEWAY_MODELS
        .iter()
        .find(|model| model.config_key == config_key)
}

pub fn ai_gateway_model_for_labels<'a>(
    labels: impl IntoIterator<Item = &'a str>,
) -> Option<&'static AiGatewayModel> {
    let normalized_labels: Vec<_> = labels
        .into_iter()
        .map(normalize_ai_gateway_model_match_text)
        .collect();

    AI_GATEWAY_MODELS.iter().find(|model| {
        model.match_patterns.iter().any(|pattern| {
            normalized_labels
                .iter()
                .any(|label| label.contains(pattern))
        })
    })
}

fn normalize_ai_gateway_model_match_text(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

pub fn is_ai_gateway_base_url(url: &str) -> bool {
    url.trim()
        .trim_end_matches('/')
        .eq_ignore_ascii_case(AI_GATEWAY_BASE_URL)
}

/// Emitted when user-provided API keys are updated in-memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiKeyManagerEvent {
    KeysUpdated,
}

/// User-provided API keys for AI providers.
///
/// These are used for "Bring Your Own API Key" functionality, allowing
/// users to use their own API keys instead of Warp's.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiKeys {
    pub google: Option<String>,
    pub anthropic: Option<String>,
    pub openai: Option<String>,
    pub open_router: Option<String>,
    pub ai_gateway: Option<String>,
    pub custom_endpoints: Vec<CustomEndpoint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomEndpoint {
    pub name: String,
    pub url: String,
    pub api_key: String,
    pub models: Vec<CustomEndpointModel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomEndpointModel {
    pub name: String,
    pub alias: Option<String>,
    /// Stable identifier used as `ModelConfig.{base,coding,cli_agent,computer_use_agent}` and
    /// as the `CustomModelProviders.providers[*].models[*].config_key` on the request wire.
    /// Generated as a UUIDv4 at model creation.
    pub config_key: String,
}

impl CustomEndpointModel {
    /// Picker label: prefer the user-provided alias; fall back to the raw model name
    /// so a row is never blank.
    pub fn display_label(&self) -> &str {
        match self.alias.as_deref() {
            Some(alias) if !alias.trim().is_empty() => alias,
            _ => &self.name,
        }
    }
}

impl ApiKeys {
    pub fn ai_gateway_key(&self) -> Option<&str> {
        self.ai_gateway
            .as_deref()
            .filter(|key| !key.trim().is_empty())
    }

    pub fn has_ai_gateway_key(&self) -> bool {
        self.ai_gateway_key().is_some()
    }

    pub fn api_key_for_custom_endpoint<'a>(
        &'a self,
        endpoint: &'a CustomEndpoint,
    ) -> Option<&'a str> {
        if !endpoint.api_key.trim().is_empty() {
            return Some(endpoint.api_key.as_str());
        }

        is_ai_gateway_base_url(&endpoint.url)
            .then(|| self.ai_gateway_key())
            .flatten()
    }

    pub fn has_any_key(&self) -> bool {
        self.openai.is_some()
            || self.anthropic.is_some()
            || self.google.is_some()
            || self.open_router.is_some()
            || self.has_ai_gateway_key()
            || self
                .custom_endpoints
                .iter()
                .any(|endpoint| self.api_key_for_custom_endpoint(endpoint).is_some())
    }

    /// Returns `true` when the user has at least one custom endpoint configured.
    pub fn has_custom_endpoints(&self) -> bool {
        !self.custom_endpoints.is_empty()
    }
}

/// Controls how AWS credentials are refreshed by [`ApiKeyManager`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum AwsCredentialsRefreshStrategy {
    /// Load credentials from the local AWS credential chain (~/.aws). This is the default.
    #[default]
    LocalChain,
    /// Credentials are managed externally via OIDC/STS.
    /// The task ID is used to scope the STS AssumeRoleWithWebIdentity session.
    /// The role ARN + region are the info used to assume the IAM role via STS.
    OidcManaged {
        task_id: Option<String>,
        role_arn: String,
        region: String,
    },
}

/// A structure that manages API keys for AI providers.
pub struct ApiKeyManager {
    keys: ApiKeys,
    pub(crate) aws_credentials_state: AwsCredentialsState,
    aws_credentials_refresh_strategy: AwsCredentialsRefreshStrategy,
    secure_storage_write_version: u64,
}

impl ApiKeyManager {
    pub fn new(ctx: &mut ModelContext<Self>) -> Self {
        let keys = Self::load_keys_from_secure_storage(ctx);
        Self {
            keys,
            aws_credentials_state: AwsCredentialsState::Missing,
            aws_credentials_refresh_strategy: AwsCredentialsRefreshStrategy::default(),
            secure_storage_write_version: 0,
        }
    }

    pub fn keys(&self) -> &ApiKeys {
        &self.keys
    }

    pub fn set_google_key(&mut self, key: Option<String>, ctx: &mut ModelContext<Self>) {
        self.keys.google = key;
        ctx.emit(ApiKeyManagerEvent::KeysUpdated);
        self.write_keys_to_secure_storage(ctx);
    }

    pub fn set_anthropic_key(&mut self, key: Option<String>, ctx: &mut ModelContext<Self>) {
        self.keys.anthropic = key;
        ctx.emit(ApiKeyManagerEvent::KeysUpdated);
        self.write_keys_to_secure_storage(ctx);
    }

    pub fn set_openai_key(&mut self, key: Option<String>, ctx: &mut ModelContext<Self>) {
        self.keys.openai = key;
        ctx.emit(ApiKeyManagerEvent::KeysUpdated);
        self.write_keys_to_secure_storage(ctx);
    }

    pub fn set_open_router_key(&mut self, key: Option<String>, ctx: &mut ModelContext<Self>) {
        self.keys.open_router = key;
        ctx.emit(ApiKeyManagerEvent::KeysUpdated);
        self.write_keys_to_secure_storage(ctx);
    }

    pub fn set_ai_gateway_key(&mut self, key: Option<String>, ctx: &mut ModelContext<Self>) {
        self.keys.ai_gateway = key;
        ctx.emit(ApiKeyManagerEvent::KeysUpdated);
        self.write_keys_to_secure_storage(ctx);
    }

    pub fn add_custom_endpoint(
        &mut self,
        name: String,
        url: String,
        api_key: String,
        models: Vec<(String, Option<String>, Option<String>)>,
        ctx: &mut ModelContext<Self>,
    ) {
        self.keys.custom_endpoints.push(CustomEndpoint {
            name,
            url,
            api_key,
            models: models
                .into_iter()
                .map(|(name, alias, config_key)| CustomEndpointModel {
                    name,
                    alias,
                    config_key: config_key
                        .filter(|k| !k.is_empty())
                        .unwrap_or_else(|| Uuid::new_v4().to_string()),
                })
                .collect(),
        });
        ctx.emit(ApiKeyManagerEvent::KeysUpdated);
        self.write_keys_to_secure_storage(ctx);
    }

    pub fn save_custom_endpoint(
        &mut self,
        index: usize,
        name: String,
        url: String,
        api_key: String,
        models: Vec<(String, Option<String>, Option<String>)>,
        ctx: &mut ModelContext<Self>,
    ) {
        if index >= self.keys.custom_endpoints.len() {
            return;
        }
        self.keys.custom_endpoints[index] = CustomEndpoint {
            name,
            url,
            api_key,
            models: models
                .into_iter()
                .map(|(name, alias, config_key)| CustomEndpointModel {
                    name,
                    alias,
                    config_key: config_key
                        .filter(|k| !k.is_empty())
                        .unwrap_or_else(|| Uuid::new_v4().to_string()),
                })
                .collect(),
        };
        ctx.emit(ApiKeyManagerEvent::KeysUpdated);
        self.write_keys_to_secure_storage(ctx);
    }

    pub fn remove_custom_endpoint(&mut self, index: usize, ctx: &mut ModelContext<Self>) {
        if index >= self.keys.custom_endpoints.len() {
            return;
        }
        self.keys.custom_endpoints.remove(index);
        ctx.emit(ApiKeyManagerEvent::KeysUpdated);
        self.write_keys_to_secure_storage(ctx);
    }

    pub fn clear_custom_endpoints(&mut self, ctx: &mut ModelContext<Self>) {
        if self.keys.custom_endpoints.is_empty() {
            return;
        }
        self.keys.custom_endpoints.clear();
        ctx.emit(ApiKeyManagerEvent::KeysUpdated);
        self.write_keys_to_secure_storage(ctx);
    }

    pub fn set_aws_credentials_state(
        &mut self,
        state: AwsCredentialsState,
        ctx: &mut ModelContext<Self>,
    ) {
        self.aws_credentials_state = state;
        ctx.emit(ApiKeyManagerEvent::KeysUpdated);
    }

    pub fn aws_credentials_state(&self) -> &AwsCredentialsState {
        &self.aws_credentials_state
    }

    pub fn aws_credentials_refresh_strategy(&self) -> AwsCredentialsRefreshStrategy {
        self.aws_credentials_refresh_strategy.clone()
    }

    pub fn set_aws_credentials_refresh_strategy(
        &mut self,
        strategy: AwsCredentialsRefreshStrategy,
    ) {
        self.aws_credentials_refresh_strategy = strategy;
    }

    /// Builds the `CustomModelProviders` registry that ships with agent requests.
    ///
    /// Emits one [`CustomModelProvider`] per configured [`CustomEndpoint`], each populated with
    /// all of its [`CustomEndpointModel`]s. When a Vercel AI Gateway key is present, it can also
    /// emit Warp-managed Gateway models so gated built-in model IDs can route through BYOK.
    /// The per-model `config_key` is what the server uses to map a
    /// `ModelConfig.{base,coding,cli_agent,computer_use_agent}` selection back to a
    /// user-provided endpoint, so it MUST match the locally stored ID.
    ///
    /// Returns `None` when no requested provider has usable models and API key material.
    pub fn custom_model_providers_for_request(
        &self,
        include_custom_models: bool,
        include_ai_gateway_models: bool,
    ) -> Option<api::request::settings::CustomModelProviders> {
        if !include_custom_models && !include_ai_gateway_models {
            return None;
        }

        let mut providers: Vec<_> = if include_custom_models {
            self.keys
                .custom_endpoints
                .iter()
                .filter(|endpoint| !endpoint.url.trim().is_empty())
                .filter_map(|endpoint| {
                    let api_key = self.keys.api_key_for_custom_endpoint(endpoint)?;
                    Some(
                        api::request::settings::custom_model_providers::CustomModelProvider {
                            base_url: endpoint.url.clone(),
                            api_key: api_key.to_string(),
                            models: endpoint
                                .models
                                .iter()
                                .filter(|m| !m.name.trim().is_empty() && !m.config_key.is_empty())
                                .map(|m| {
                                    api::request::settings::custom_model_providers::CustomModel {
                                        slug: m.name.clone(),
                                        config_key: m.config_key.clone(),
                                    }
                                })
                                .collect(),
                        },
                    )
                })
                .filter(|provider| !provider.models.is_empty())
                .collect()
        } else {
            Vec::new()
        };

        if include_ai_gateway_models {
            let Some(api_key) = self.keys.ai_gateway_key() else {
                return (!providers.is_empty())
                    .then_some(api::request::settings::CustomModelProviders { providers });
            };

            let configured_ai_gateway_slugs: HashSet<_> = self
                .keys
                .custom_endpoints
                .iter()
                .filter(|endpoint| {
                    is_ai_gateway_base_url(&endpoint.url)
                        && self.keys.api_key_for_custom_endpoint(endpoint).is_some()
                })
                .flat_map(|endpoint| endpoint.models.iter().map(|model| model.name.trim()))
                .collect();
            let models: Vec<_> = AI_GATEWAY_MODELS
                .iter()
                .filter(|model| !configured_ai_gateway_slugs.contains(model.slug))
                .map(
                    |model| api::request::settings::custom_model_providers::CustomModel {
                        slug: model.slug.to_string(),
                        config_key: model.config_key.to_string(),
                    },
                )
                .collect();

            if !models.is_empty() {
                providers.push(
                    api::request::settings::custom_model_providers::CustomModelProvider {
                        base_url: AI_GATEWAY_BASE_URL.to_string(),
                        api_key: api_key.to_string(),
                        models,
                    },
                );
            }
        }

        if providers.is_empty() {
            None
        } else {
            Some(api::request::settings::CustomModelProviders { providers })
        }
    }

    pub fn api_keys_for_request(
        &self,
        include_byo_keys: bool,
        include_aws_bedrock_credentials: bool,
    ) -> Option<api::request::settings::ApiKeys> {
        let anthropic = include_byo_keys
            .then(|| self.keys.anthropic.clone())
            .flatten()
            .unwrap_or_default();
        let openai = include_byo_keys
            .then(|| self.keys.openai.clone())
            .flatten()
            .unwrap_or_default();
        let google = include_byo_keys
            .then(|| self.keys.google.clone())
            .flatten()
            .unwrap_or_default();
        let open_router = include_byo_keys
            .then(|| self.keys.open_router.clone())
            .flatten()
            .unwrap_or_default();
        let ai_gateway = include_byo_keys
            .then(|| self.keys.ai_gateway.clone())
            .flatten()
            .unwrap_or_default();

        // Also include credentials when running with OIDC-managed Bedrock inference, regardless
        // of the per-user setting flag (which only applies to the local credential chain path).
        let include_aws = include_aws_bedrock_credentials
            || matches!(
                self.aws_credentials_refresh_strategy,
                AwsCredentialsRefreshStrategy::OidcManaged { .. }
            );
        let aws_credentials = include_aws
            .then(|| match self.aws_credentials_state {
                AwsCredentialsState::Loaded {
                    ref credentials, ..
                } => Some(credentials.clone().into()),
                _ => None,
            })
            .flatten();

        if anthropic.is_empty()
            && openai.is_empty()
            && google.is_empty()
            && open_router.is_empty()
            && ai_gateway.is_empty()
            && aws_credentials.is_none()
        {
            None
        } else {
            Some(api::request::settings::ApiKeys {
                anthropic,
                openai,
                google,
                open_router,
                ai_gateway,
                allow_use_of_warp_credits: false,
                aws_credentials,
                ..Default::default()
            })
        }
    }

    fn load_keys_from_secure_storage(ctx: &mut ModelContext<Self>) -> ApiKeys {
        let key_json = match ctx.secure_storage().read_value(SECURE_STORAGE_KEY) {
            Ok(json) => json,
            Err(e) => {
                if !matches!(e, secure_storage::Error::NotFound) {
                    log::error!("Failed to read API keys from secure storage: {e:#}");
                }
                return ApiKeys::default();
            }
        };

        match serde_json::from_str(&key_json) {
            Ok(keys) => keys,
            Err(e) => {
                log::error!("Failed to deserialize API keys: {e:#}");
                ApiKeys::default()
            }
        }
    }

    fn write_keys_to_secure_storage(&mut self, ctx: &mut ModelContext<Self>) {
        let json = match serde_json::to_string(&self.keys) {
            Ok(json) => json,
            Err(e) => {
                log::error!("Failed to serialize API keys: {e:#}");
                return;
            }
        };
        self.secure_storage_write_version += 1;
        let write_version = self.secure_storage_write_version;

        // Defer the keychain write so it doesn't block the current event
        // processing. The in-memory state is already updated and events
        // already emitted, so the UI updates immediately while the
        // potentially slow platform secure-storage call runs in a
        // subsequent main-thread callback. Skip stale callbacks so older
        // writes cannot complete after and overwrite a newer payload.
        ctx.spawn(async move { json }, move |me, json, ctx| {
            if write_version != me.secure_storage_write_version {
                return;
            }
            if let Err(e) = ctx.secure_storage().write_value(SECURE_STORAGE_KEY, &json) {
                log::error!("Failed to write API keys to secure storage: {e:#}");
            }
        });
    }
}

impl Entity for ApiKeyManager {
    type Event = ApiKeyManagerEvent;
}

impl SingletonEntity for ApiKeyManager {}

#[cfg(test)]
#[path = "api_keys_tests.rs"]
mod tests;
