use sha1::{Sha1, Digest};

/// Check if a password has been exposed in data breaches
/// Uses k-anonymity model - only sends first 5 chars of hash to API
pub async fn check_password_breach(password: &str) -> Result<BreachResult, String> {
    // Step 1: Hash the password with SHA-1
    let mut hasher = Sha1::new();
    hasher.update(password.as_bytes());
    let hash = format!("{:X}", hasher.finalize());
    
    // Step 2: Split hash - send first 5 chars, check locally for rest
    let prefix = &hash[0..5];
    let suffix = &hash[5..];
    
    // Step 3: Query HIBP API with prefix only (k-anonymity for privacy)
    let url = format!("https://api.pwnedpasswords.com/range/{}", prefix);
    
    let client = reqwest::Client::builder()
        .user_agent("Password-Security-Suite/1.0")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;
    
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to query HIBP API: {}", e))?;
    
    if !response.status().is_success() {
        return Err(format!("HIBP API returned error: {}", response.status()));
    }
    
    let body = response
        .text()
        .await
        .map_err(|e| format!("Failed to read response: {}", e))?;
    
    // Step 4: Check if our suffix appears in results
    for line in body.lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() == 2 {
            let hash_suffix = parts[0];
            let count: u64 = parts[1].parse().unwrap_or(0);
            
            if hash_suffix == suffix {
                return Ok(BreachResult {
                    is_breached: true,
                    breach_count: count,
                    message: format!(
                        "⚠️ CRITICAL: This password has been seen {} times in data breaches!",
                        count
                    ),
                });
            }
        }
    }
    
    // Password not found in breaches
    Ok(BreachResult {
        is_breached: false,
        breach_count: 0,
        message: "✓ Good news! This password has not been found in known data breaches.".to_string(),
    })
}

#[derive(Debug, Clone)]
pub struct BreachResult {
    pub is_breached: bool,
    pub breach_count: u64,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_common_password_is_breached() {
        let result = check_password_breach("password").await;
        assert!(result.is_ok());
        let breach = result.unwrap();
        assert!(breach.is_breached, "Common password should be breached");
        assert!(breach.breach_count > 0);
        println!("'password' found {} times", breach.breach_count);
    }
    
    #[tokio::test]
    async fn test_strong_password_not_breached() {
        // Very unlikely to be breached
        let result = check_password_breach("Xk9#mP2$qL7@nR4!2024Test").await;
        assert!(result.is_ok());
        let breach = result.unwrap();
        println!("Strong password breach status: {}", breach.is_breached);
    }
}
