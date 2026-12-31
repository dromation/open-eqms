use open_eqms_runtime_contracts::{
    AuthorizationEffect, AuthorizationRequest, AuthorizationTarget, CallerPermissionContext,
    PermissionAction,
};
use open_eqms_security::{
    AuthorizationTraceConfig, ExactAuthorizationRule, SecurityEngine, SecurityPolicy,
    SecurityPolicyRevision, SecurityProviderId,
};

/// Caller/permission context used by every demo CLI invocation.
pub const DEMO_CALLER_CONTEXT: &str = "demo-operator";

/// Action requested for each candidate record during Query Engine execution.
pub const DEMO_QUERY_READ_ACTION: &str = "query.read-record";

/// Builds a minimal, deterministic exact-match Security policy (SPEC-007) that
/// grants the demo operator read access to exactly the supplied asset
/// identities, denying everything else by default. The demo never attempts to
/// classify fields as critical/non-critical or imply any policy this minimal
/// provider does not actually implement.
pub fn demo_query_security_engine(
    source_namespace: &str,
    object_type: &str,
    asset_ids: impl IntoIterator<Item = String>,
) -> Result<SecurityEngine, String> {
    demo_query_security_engine_for_records(
        source_namespace,
        asset_ids
            .into_iter()
            .map(|asset_id| (object_type.to_owned(), asset_id)),
    )
}

/// The policy asked when something is sent out: the demo operator may send each of these
/// records, and Security then holds that against the classification of the record.
pub fn demo_export_security_engine(
    source_namespace: &str,
    records: impl IntoIterator<Item = (String, String)>,
) -> Result<SecurityEngine, String> {
    engine_for(source_namespace, open_eqms_security::EXPORT_ACTION, records)
}

/// Same policy as `demo_query_security_engine`, for sources whose records carry
/// differing record types. Each item is `(record_type, record_id)`.
pub fn demo_query_security_engine_for_records(
    source_namespace: &str,
    records: impl IntoIterator<Item = (String, String)>,
) -> Result<SecurityEngine, String> {
    engine_for(source_namespace, DEMO_QUERY_READ_ACTION, records)
}

fn engine_for(
    source_namespace: &str,
    action: &str,
    records: impl IntoIterator<Item = (String, String)>,
) -> Result<SecurityEngine, String> {
    let mut policy = SecurityPolicy::new(
        SecurityPolicyRevision::new("demo-query-policy-v1"),
        SecurityProviderId::new("demo-security"),
        AuthorizationEffect::Deny,
        AuthorizationTraceConfig::new("demo-query", "2026-07-15T10:00:00Z"),
    )
    .map_err(|error| error.to_string())?;

    for (record_type, record_id) in records {
        let request = AuthorizationRequest::new(
            CallerPermissionContext::new(DEMO_CALLER_CONTEXT),
            PermissionAction::new(action),
            AuthorizationTarget::new(source_namespace, record_type, record_id),
        );
        let rule = ExactAuthorizationRule::new(request, AuthorizationEffect::Allow)
            .map_err(|error| error.to_string())?;
        policy
            .add_exact_rule(rule)
            .map_err(|error| error.to_string())?;
    }

    Ok(SecurityEngine::new(policy))
}
