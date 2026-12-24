use cyrano_domain::value_objects::Authorization;

/// What [`AuthorizeToolCallService`](crate::services::AuthorizeToolCallService) returns.
pub struct AuthorizeToolCallServiceResponse {
    pub authorization: Authorization,
}
