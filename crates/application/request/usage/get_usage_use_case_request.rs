use cyrano_domain::value_objects::UsagePeriod;

/// What [`GetUsageUseCase`](crate::use_cases::usage::GetUsageUseCase) takes.
pub struct GetUsageUseCaseRequest {
    pub period: UsagePeriod,
}
