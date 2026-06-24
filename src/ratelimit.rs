use governor::middleware::NoOpMiddleware;
use std::sync::Arc;
use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder, key_extractor::PeerIpKeyExtractor};

pub fn create_rate_limit_layer(
    requests_per_second: u32,
    burst_size: u32,
) -> GovernorLayer<PeerIpKeyExtractor, NoOpMiddleware> {
    let mut builder = GovernorConfigBuilder::default();
    builder.per_second(requests_per_second as u64);
    builder.burst_size(burst_size);
    let config = builder.finish().unwrap();

    GovernorLayer {
        config: Arc::new(config),
    }
}

pub fn create_strict_rate_limit() -> GovernorLayer<PeerIpKeyExtractor, NoOpMiddleware> {
    // Strict rate limit for expensive endpoints (exports, AI processing)
    create_rate_limit_layer(5, 10)
}

pub fn create_standard_rate_limit() -> GovernorLayer<PeerIpKeyExtractor, NoOpMiddleware> {
    // Standard rate limit for API endpoints
    create_rate_limit_layer(30, 60)
}

pub fn create_generous_rate_limit() -> GovernorLayer<PeerIpKeyExtractor, NoOpMiddleware> {
    // Generous rate limit for read-only endpoints (health, list captures)
    create_rate_limit_layer(100, 200)
}
