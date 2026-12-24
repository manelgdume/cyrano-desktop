//! Parsing every command request needs: ids and model keys arrive as strings.

use crate::ipc::IpcError;
use cyrano_domain::value_objects::ModelRef;
use std::str::FromStr;

pub fn parse_id<T: FromStr>(raw: &str, what: &str) -> Result<T, IpcError> {
    raw.parse()
        .map_err(|_| IpcError::invalid_input(format!("invalid {what} id `{raw}`")))
}

pub fn parse_opt_id<T: FromStr>(raw: Option<&str>, what: &str) -> Result<Option<T>, IpcError> {
    raw.map(|r| parse_id(r, what)).transpose()
}

pub fn parse_model(raw: &str) -> Result<ModelRef, IpcError> {
    ModelRef::parse(raw).map_err(|e| IpcError::invalid_input(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::IpcErrorKind;
    use cyrano_domain::entities::ProjectId;

    #[test]
    fn rejects_malformed_ids() {
        let error = parse_id::<ProjectId>("nope", "project").unwrap_err();
        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, "invalid project id `nope`")
        );
    }
}
