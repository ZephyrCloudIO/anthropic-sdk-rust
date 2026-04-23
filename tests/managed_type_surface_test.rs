use anthropic_sdk::types::beta::*;
use serde_json::json;

fn assert_type<T>() {}

#[test]
fn representative_go_managed_type_names_compile() {
    assert_type::<BetaManagedAgentsAgentSkillUnion>();
    assert_type::<BetaManagedAgentsAgentToolUnion>();
    assert_type::<BetaManagedAgentsMCPServerURLDefinition>();
    assert_type::<BetaManagedAgentsModelConfig>();
    assert_type::<BetaAgentNewParams>();
    assert_type::<BetaCloudConfig>();
    assert_type::<BetaEnvironmentNewParams>();
    assert_type::<BetaManagedAgentsSessionAgent>();
    assert_type::<BetaSessionNewParams>();
    assert_type::<BetaManagedAgentsGitHubRepositoryResource>();
    assert_type::<BetaManagedAgentsMemoryStoreResource>();
    assert_type::<BetaSessionResourceGetResponseUnion>();
    assert_type::<BetaManagedAgentsEventParamsUnion>();
    assert_type::<BetaManagedAgentsUserMessageEventParams>();
    assert_type::<BetaManagedAgentsUserToolConfirmationEvent>();
    assert_type::<BetaManagedAgentsCredentialAuthUnion>();
    assert_type::<BetaVaultCredentialNewParams>();
    assert_type::<BetaManagedAgentsDeletedVault>();
    assert_type::<BetaMemoryStoreMemoryListParams>();
    assert_type::<BetaManagedAgentsActorUnion>();
    assert_type::<BetaUserProfileEnrollmentURL>();
}

#[test]
fn flexible_managed_type_aliases_round_trip_unknown_fields() {
    let tool: BetaManagedAgentsCustomTool = serde_json::from_value(json!({
        "type": "custom",
        "name": "lookup",
        "description": "Lookup a record",
        "input_schema": {"type": "object"},
        "vendor_extension": true
    }))
    .expect("custom tool alias should deserialize");

    assert_eq!(tool.kind.as_deref(), Some("custom"));
    assert_eq!(tool.name.as_deref(), Some("lookup"));
    assert_eq!(
        tool.extra.get("input_schema"),
        Some(&json!({"type": "object"}))
    );
    assert_eq!(tool.extra.get("vendor_extension"), Some(&json!(true)));
}
