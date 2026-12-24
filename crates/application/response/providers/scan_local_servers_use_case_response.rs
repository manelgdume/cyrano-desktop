use cyrano_domain::entities::ServerProbe;

/// What [`ScanLocalServersUseCase`](crate::use_cases::providers::ScanLocalServersUseCase) gives back.
pub struct ScanLocalServersUseCaseResponse {
    pub servers: Vec<ServerProbe>,
}
