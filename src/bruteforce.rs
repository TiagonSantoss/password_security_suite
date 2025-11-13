use std::time::{Duration, Instant};

/// Result of a brute force attack attempt
#[derive(Debug, Clone)]
pub struct BruteForceResult {
    pub cracked: bool,
    pub attempts: u64,
    pub duration: Duration,
    pub password_found: Option<String>,
    pub attempts_per_second: f64,
}

/// Simulate a real brute force attack on a password
/// WARNING: Only works for short passwords due to computational limits
pub fn brute_force_attack(
    target_password: &str,
    max_length: usize,
    timeout_seconds: u64,
) -> BruteForceResult {
    let start = Instant::now();
    let timeout = Duration::from_secs(timeout_seconds);
    
    // Safety check - don't attempt passwords longer than max_length
    if target_password.len() > max_length {
        return BruteForceResult {
            cracked: false,
            attempts: 0,
            duration: Duration::from_secs(0),
            password_found: None,
            attempts_per_second: 0.0,
        };
    }
    
    // Define character set (lowercase + numbers for performance)
    // Full charset would take exponentially longer
    let charset = "abcdefghijklmnopqrstuvwxyz0123456789";
    let chars: Vec<char> = charset.chars().collect();
    
    let mut total_attempts = 0u64;
    
    // Try all lengths from 1 to max_length
    for length in 1..=max_length {
        if start.elapsed() > timeout {
            break;
        }
        
        let result = try_length(
            target_password,
            &chars,
            length,
            &mut total_attempts,
            start,
            timeout,
        );
        
        if let Some(found) = result {
            let duration = start.elapsed();
            return BruteForceResult {
                cracked: true,
                attempts: total_attempts,
                duration,
                password_found: Some(found),
                attempts_per_second: total_attempts as f64 / duration.as_secs_f64(),
            };
        }
    }
    
    // Timeout reached or all combinations tried
    let duration = start.elapsed();
    BruteForceResult {
        cracked: false,
        attempts: total_attempts,
        duration,
        password_found: None,
        attempts_per_second: if duration.as_secs_f64() > 0.0 {
            total_attempts as f64 / duration.as_secs_f64()
        } else {
            0.0
        },
    }
}

/// Try all combinations of a specific length
fn try_length(
    target: &str,
    charset: &[char],
    length: usize,
    attempts: &mut u64,
    start: Instant,
    timeout: Duration,
) -> Option<String> {
    let mut indices = vec![0usize; length];
    
    loop {
        // Check timeout every 10000 attempts for performance
        if *attempts % 10000 == 0 && start.elapsed() > timeout {
            return None;
        }
        
        // Build current guess from indices
        let guess: String = indices.iter().map(|&i| charset[i]).collect();
        *attempts += 1;
        
        // Check if we found it
        if guess == target {
            return Some(guess);
        }
        
        // Increment indices (like counting in base-N)
        let mut pos = length - 1;
        loop {
            indices[pos] += 1;
            
            if indices[pos] < charset.len() {
                break;
            }
            
            indices[pos] = 0;
            
            if pos == 0 {
                // Tried all combinations of this length
                return None;
            }
            
            pos -= 1;
        }
    }
}

/// Simulate a dictionary attack (much faster than brute force)
pub fn dictionary_attack(target_password: &str) -> DictionaryResult {
    let start = Instant::now();
    let mut attempts = 0u64;
    
    // Common passwords list
    const DICTIONARY: &[&str] = &[
        "password", "123456", "12345678", "qwerty", "abc123", "monkey",
        "letmein", "trustno1", "dragon", "baseball", "iloveyou", "master",
        "sunshine", "ashley", "bailey", "shadow", "superman", "qazwsx",
        "michael", "football", "welcome", "jesus", "ninja", "mustang",
        "password1", "password123", "admin", "root", "test", "guest",
        "user", "letmein1", "abc12345", "qwerty123", "welcome1",
    ];
    
    let target_lower = target_password.to_lowercase();
    
    // Try each dictionary word
    for &word in DICTIONARY {
        attempts += 1;
        if word == target_lower {
            return DictionaryResult {
                cracked: true,
                attempts,
                duration: start.elapsed(),
                word_found: Some(word.to_string()),
            };
        }
    }
    
    // Try common variations
    for &word in DICTIONARY {
        // Try with capital first letter
        attempts += 1;
        let capitalized = capitalize(word);
        if capitalized == target_password {
            return DictionaryResult {
                cracked: true,
                attempts,
                duration: start.elapsed(),
                word_found: Some(capitalized),
            };
        }
        
        // Try with numbers at end
        for num in &["1", "12", "123", "1234", "2024", "2023", "!", "!1"] {
            attempts += 1;
            let variation = format!("{}{}", word, num);
            if variation == target_lower {
                return DictionaryResult {
                    cracked: true,
                    attempts,
                    duration: start.elapsed(),
                    word_found: Some(variation),
                };
            }
            
            // Try capitalized + number
            attempts += 1;
            let cap_variation = format!("{}{}", capitalize(word), num);
            if cap_variation == target_password {
                return DictionaryResult {
                    cracked: true,
                    attempts,
                    duration: start.elapsed(),
                    word_found: Some(cap_variation),
                };
            }
        }
    }
    
    DictionaryResult {
        cracked: false,
        attempts,
        duration: start.elapsed(),
        word_found: None,
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

#[derive(Debug, Clone)]
pub struct DictionaryResult {
    pub cracked: bool,
    pub attempts: u64,
    pub duration: Duration,
    pub word_found: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_brute_force_short_password() {
        let result = brute_force_attack("abc", 4, 10);
        assert!(result.cracked, "Should crack 'abc'");
        assert_eq!(result.password_found, Some("abc".to_string()));
        println!("Cracked 'abc' in {} attempts, {:.2} attempts/sec", 
                 result.attempts, result.attempts_per_second);
    }
    
    #[test]
    fn test_brute_force_timeout() {
        // This should timeout (too long)
        let result = brute_force_attack("test123456", 10, 1);
        assert!(!result.cracked, "Should timeout on long password");
    }
    
    #[test]
    fn test_dictionary_attack_common() {
        let result = dictionary_attack("password");
        assert!(result.cracked, "Should crack 'password'");
        assert!(result.attempts < 100, "Should find in first 100 attempts");
    }
    
    #[test]
    fn test_dictionary_attack_variation() {
        let result = dictionary_attack("Password123");
        assert!(result.cracked, "Should crack 'Password123'");
        println!("Cracked 'Password123' in {} attempts", result.attempts);
    }
    
    #[test]
    fn test_dictionary_attack_strong() {
        let result = dictionary_attack("Xk9#mP2$qL7@");
        assert!(!result.cracked, "Should not crack strong password");
    }
    
    #[test]
    fn test_performance() {
        let start = Instant::now();
        let result = brute_force_attack("test", 4, 5);
        let duration = start.elapsed();
        
        println!("Performance test:");
        println!("  Attempts: {}", result.attempts);
        println!("  Duration: {:?}", duration);
        println!("  Speed: {:.0} attempts/second", result.attempts_per_second);
    }
}

