#[cfg(test)]
mod tests {
    use reversa::config::{Config, UpstreamService};
    use std::collections::HashMap;

    #[test]
    fn test_upstream_service_deserialize() {
        let toml_content = r#"
name = "api"
base_url = "http://localhost:3001"
prefix = "/api"
"#;

        let service: UpstreamService = toml::from_str(toml_content).unwrap();

        assert_eq!(service.name, "api");
        assert_eq!(service.base_url, "http://localhost:3001");
        assert_eq!(service.prefix, "/api");
    }

    #[test]
    fn test_config_empty_with_defaults() {
        let toml_content = "";

        let config: Config = toml::from_str(toml_content).unwrap();

        assert!(config.services.is_empty());
    }

    #[test]
    fn test_services_by_prefix_function() {
        let service = UpstreamService {
            name: "api".to_string(),
            base_url: "http://localhost:3001".to_string(),
            prefix: "/api".to_string(),
        };

        let config = Config {
            services: vec![service],
        };

        let services = config.services_by_prefix();

        assert!(services.contains_key("/api"));
    }
}
