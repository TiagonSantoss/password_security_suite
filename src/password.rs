use crate::models::GenerateRequest;
use rand::Rng;

/// Generate a cryptographically secure random password
pub fn generate_password(config: &GenerateRequest) -> String {
    // Build character pool based on user selections
    let mut charset = String::new();
    
    if config.use_lowercase {
        charset.push_str("abcdefghijklmnopqrstuvwxyz");
    }
    if config.use_uppercase {
        charset.push_str("ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    }
    if config.use_numbers {
        charset.push_str("0123456789");
    }
    if config.use_symbols {
        charset.push_str("!@#$%^&*()_+-=[]{}|;:,.<>?");
    }
    
    // Fallback to lowercase if nothing selected
    if charset.is_empty() {
        charset.push_str("abcdefghijklmnopqrstuvwxyz");
    }
    
    // Convert to vector for efficient random access
    let charset_chars: Vec<char> = charset.chars().collect();
    
    // Get cryptographically secure RNG
    let mut rng = rand::thread_rng();
    
    // Generate password by picking random characters
    (0..config.length)
        .map(|_| {
            let idx = rng.gen_range(0..charset_chars.len());
            charset_chars[idx]
        })
        .collect()
}

/// Generate a passphrase using random words
pub fn generate_passphrase(word_count: usize) -> String {
    const WORDS: &[&str] = &[
        "correct", "horse", "battery", "staple", "python", "mountain",
        "river", "sunset", "ocean", "forest", "thunder", "rainbow",
        "dragon", "castle", "wizard", "knight", "galaxy", "planet"
    ];
    
    let mut rng = rand::thread_rng();
    let mut words = Vec::new();
    
    for _ in 0..word_count {
        let idx = rng.gen_range(0..WORDS.len());
        words.push(WORDS[idx]);
    }
    
    words.join("-")
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_password_length() {
        let config = GenerateRequest {
            length: 20,
            use_lowercase: true,
            use_uppercase: true,
            use_numbers: true,
            use_symbols: true,
        };
        
        let password = generate_password(&config);
        assert_eq!(password.len(), 20);
    }
    
    #[test]
    fn test_passphrase_generation() {
        let passphrase = generate_passphrase(4);
        assert!(passphrase.contains('-'));
        assert!(passphrase.len() > 0);
    }
}

