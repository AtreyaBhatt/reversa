#[cfg(test)]
mod tests {
    use reversa::metrics::{MetricsAggregator, ComputedMetrics};
    
    #[tokio::test]
    async fn test_metrics_record() {
        let aggregator = MetricsAggregator::new();
        
        aggregator.record_request("api", "GET", "/test", 200, 50).await;
        aggregator.record_request("api", "GET", "/test", 200, 100).await;
        
        let metrics: ComputedMetrics = aggregator.compute().await;
        
        assert_eq!(metrics.request_count, 2);
        assert_eq!(metrics.error_count, 0);
    }
    
    #[tokio::test]
    async fn test_metrics_error_count() {
        let aggregator = MetricsAggregator::new();
        
        aggregator.record_request("api", "GET", "/test", 200, 50).await;
        aggregator.record_request("api", "GET", "/test", 500, 100).await;
        
        let metrics = aggregator.compute().await;
        
        assert_eq!(metrics.error_count, 1);
    }
    
    #[tokio::test]
    async fn test_metrics_latency() {
        let aggregator = MetricsAggregator::new();
        
        aggregator.record_request("api", "GET", "/test", 200, 100).await;
        
        let metrics = aggregator.compute().await;
        
        assert!(metrics.avg_latency > 0.0);
    }
}