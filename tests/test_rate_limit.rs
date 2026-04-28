#[cfg(test)]
mod tests {
    use reversa::rate_limiter::{AppRateLimiter, IpRateLimiter, RateLimitConfig};

    #[test]
    fn test_ip_rate_limiter_allows_within_limit() {
        let limiter = IpRateLimiter::new(10, 10);

        for _ in 0..10 {
            assert!(limiter.check("127.0.0.1"), "Should be allowed within limit");
        }
    }

    #[test]
    fn test_ip_rate_limiter_rejects_over_limit() {
        let limiter = IpRateLimiter::new(2, 2);

        assert!(limiter.check("192.168.1.1"), "Request 1 should be allowed");
        assert!(limiter.check("192.168.1.1"), "Request 2 should be allowed");
        assert!(
            !limiter.check("192.168.1.1"),
            "Request 3 should be rejected"
        );
    }

    #[test]
    fn test_ip_rate_limiter_different_ips() {
        let limiter = IpRateLimiter::new(1, 1);

        assert!(limiter.check("10.0.0.1"), "IP 1 should be allowed");
        assert!(
            limiter.check("10.0.0.2"),
            "IP 2 should be allowed separately"
        );
    }

    #[test]
    fn test_app_rate_limiter_per_service() {
        let config = RateLimitConfig::new(5, 5);
        let limiter = AppRateLimiter::new(config);

        for _ in 0..5 {
            assert!(limiter.check("api"), "Should be allowed within limit");
        }
    }
}
