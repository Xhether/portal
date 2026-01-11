use crate::error::{AppError, AppResult};

/// Parsed URL components from a gateway request
#[derive(Debug, Clone)]
pub struct ParsedProxyUrl {
    /// The user's wallet address
    pub wallet_address: String,
    /// The target API domain (e.g., "api.zyte.com")
    pub domain: String,
    /// The path on the target API (e.g., "/scrape")
    pub path: String,
    /// Query string (if any)
    pub query: Option<String>,
    /// Full target URL to forward the request to
    pub target_url: String,
}

/// Parse the gateway request URL into components
/// 
/// URL format: /v1/{wallet_address}/{domain}/{path}
/// Example: /v1/0xABC.../api.zyte.com/v1/scrape?query=foo
pub fn parse_proxy_url(path: &str, query: Option<&str>) -> AppResult<ParsedProxyUrl> {
    // Remove leading slash and split
    let path = path.trim_start_matches('/');
    
    // Expected format: v1/{wallet}/{target_url}
    let parts: Vec<&str> = path.splitn(3, '/').collect();
    
    if parts.len() < 3 {
        return Err(AppError::InvalidTargetUrl);
    }
    
    let version = parts[0];
    if version != "v1" {
        return Err(AppError::BadRequest(format!(
            "Unsupported API version: {}. Use /v1/",
            version
        )));
    }
    
    let wallet_address = parts[1].to_string();
    if wallet_address.is_empty() {
        return Err(AppError::MissingWalletAddress);
    }
    
    // Validate wallet address format (basic check)
    if !wallet_address.starts_with("0x") || wallet_address.len() < 10 {
        return Err(AppError::BadRequest(
            "Invalid wallet address format. Expected 0x...".into(),
        ));
    }
    
    let target_path = parts[2];
    if target_path.is_empty() {
        return Err(AppError::InvalidTargetUrl);
    }
    
    // Parse domain from target path
    // "api.zyte.com/v1/scrape" -> domain: "api.zyte.com", path: "/v1/scrape"
    let (domain, api_path) = if let Some(slash_pos) = target_path.find('/') {
        (
            target_path[..slash_pos].to_string(),
            format!("/{}", &target_path[slash_pos + 1..]),
        )
    } else {
        (target_path.to_string(), "/".to_string())
    };
    
    if domain.is_empty() {
        return Err(AppError::InvalidTargetUrl);
    }
    
    // Build full target URL
    // Use HTTP for localhost/127.0.0.1, HTTPS for everything else
    let scheme = if domain.starts_with("localhost") || domain.starts_with("127.0.0.1") {
        "http"
    } else {
        "https"
    };
    
    let target_url = if let Some(q) = query {
        format!("{}://{}{}?{}", scheme, domain, api_path, q)
    } else {
        format!("{}://{}{}", scheme, domain, api_path)
    };
    
    Ok(ParsedProxyUrl {
        wallet_address,
        domain,
        path: api_path,
        query: query.map(|s| s.to_string()),
        target_url,
    })
}

/// Extract just the domain from a target path
pub fn extract_domain(target_path: &str) -> AppResult<String> {
    let path = target_path.trim_start_matches('/');
    
    if let Some(slash_pos) = path.find('/') {
        Ok(path[..slash_pos].to_string())
    } else {
        Ok(path.to_string())
    }
}

/// Extract the endpoint path from a target path
pub fn extract_endpoint(target_path: &str) -> String {
    let path = target_path.trim_start_matches('/');
    
    if let Some(slash_pos) = path.find('/') {
        format!("/{}", &path[slash_pos + 1..])
    } else {
        "/".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_proxy_url_basic() {
        let result = parse_proxy_url("/v1/0xABC123456789/api.zyte.com/scrape", None).unwrap();
        
        assert_eq!(result.wallet_address, "0xABC123456789");
        assert_eq!(result.domain, "api.zyte.com");
        assert_eq!(result.path, "/scrape");
        assert_eq!(result.target_url, "https://api.zyte.com/scrape");
    }

    #[test]
    fn test_parse_proxy_url_with_query() {
        let result = parse_proxy_url(
            "/v1/0xABC123456789/api.zyte.com/scrape",
            Some("url=example.com&format=json"),
        )
        .unwrap();
        
        assert_eq!(
            result.target_url,
            "https://api.zyte.com/scrape?url=example.com&format=json"
        );
    }

    #[test]
    fn test_parse_proxy_url_nested_path() {
        let result = parse_proxy_url(
            "/v1/0xABC123456789/api.example.com/v2/users/profile",
            None,
        )
        .unwrap();
        
        assert_eq!(result.domain, "api.example.com");
        assert_eq!(result.path, "/v2/users/profile");
        assert_eq!(result.target_url, "https://api.example.com/v2/users/profile");
    }

    #[test]
    fn test_parse_proxy_url_invalid() {
        assert!(parse_proxy_url("/v1/0xABC", None).is_err()); // Missing target
        assert!(parse_proxy_url("/v2/0xABC/api.com/path", None).is_err()); // Wrong version
        assert!(parse_proxy_url("/v1/invalid/api.com/path", None).is_err()); // Invalid wallet
    }

    #[test]
    fn test_extract_domain() {
        assert_eq!(extract_domain("api.zyte.com/scrape").unwrap(), "api.zyte.com");
        assert_eq!(extract_domain("api.zyte.com").unwrap(), "api.zyte.com");
    }

    #[test]
    fn test_extract_endpoint() {
        assert_eq!(extract_endpoint("api.zyte.com/scrape"), "/scrape");
        assert_eq!(extract_endpoint("api.zyte.com/v1/users/me"), "/v1/users/me");
        assert_eq!(extract_endpoint("api.zyte.com"), "/");
    }
}
