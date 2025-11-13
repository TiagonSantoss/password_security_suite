use crate::models::PasswordStrength;

/// Calculate password entropy (bits of randomness)
pub fn calculate_entropy(password: &str) -> f64 {
    let mut charset_size = 0;
    
    if password.chars().any(|c| c.is_ascii_lowercase()) {
        charset_size += 26;
    }
    if password.chars().any(|c| c.is_ascii_uppercase()) {
        charset_size += 26;
    }
    if password.chars().any(|c| c.is_ascii_digit()) {
        charset_size += 10;
    }
    if password.chars().any(|c| !c.is_alphanumeric()) {
        charset_size += 32;
    }
    
    let length = password.len() as f64;
    length * (charset_size as f64).log2()
}

/// Comprehensive password strength analysis - FIXED
pub fn analyze_password(password: &str) -> PasswordStrength {
    let entropy = calculate_entropy(password);
    let mut feedback = Vec::new();
    let mut points: i32 = 0;  // Use i32 to allow negative values during calculation
    
    // Test 1: Length check (0-3 points)
    if password.len() < 8 {
        feedback.push("⚠️ Too short - minimum 8 characters recommended".to_string());
        points += 0;
    } else if password.len() >= 16 {
        points += 3;
    } else if password.len() >= 12 {
        points += 2;
    } else {
        points += 1;
    }
    
    // Test 2: Character diversity (0-4 points)
    let has_lower = password.chars().any(|c| c.is_ascii_lowercase());
    let has_upper = password.chars().any(|c| c.is_ascii_uppercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password.chars().any(|c| !c.is_alphanumeric());
    
    let diversity = [has_lower, has_upper, has_digit, has_symbol]
        .iter()
        .filter(|&&x| x)
        .count();
    
    match diversity {
        4 => {
            points += 4;
            feedback.push("✓ Excellent character diversity".to_string());
        }
        3 => {
            points += 3;
            feedback.push("✓ Good character mix".to_string());
        }
        2 => {
            points += 2;
            feedback.push("⚠️ Add more character types for better security".to_string());
        }
        1 => {
            points += 1;
            feedback.push("⚠️ Use uppercase, lowercase, numbers, and symbols".to_string());
        }
        _ => {
            feedback.push("❌ No valid characters found".to_string());
        }
    }
    
    // Test 3: Common passwords (heavy penalty)
    const COMMON_PASSWORDS: &[&str] = &[
        "password", "123456", "12345678", "qwerty", "abc123", 
        "monkey", "letmein", "trustno1", "dragon", "baseball",
        "iloveyou", "master", "sunshine", "princess", "admin",
    ];
    
    let password_lower = password.to_lowercase();
    for &common in COMMON_PASSWORDS {
        if password_lower == common || password_lower.contains(common) {
            feedback.push(format!("❌ CRITICAL: Contains common word '{}'", common));
            points -= 5;  // Heavy penalty
            break;
        }
    }
    
    // Test 4: Sequential patterns
    if password.contains("123") || password.contains("234") || password.contains("345") ||
       password.contains("abc") || password.contains("bcd") || password.contains("cde") ||
       password.contains("qwerty") || password.contains("asdf") {
        feedback.push("⚠️ Avoid sequential patterns (123, abc, qwerty)".to_string());
        points -= 2;
    }
    
    // Test 5: Repeated characters
    if has_repeated_chars(password) {
        feedback.push("⚠️ Avoid repeated characters (aaa, 111)".to_string());
        points -= 1;
    }
    
    // Test 6: Entropy-based adjustment
    if entropy < 28.0 {
        feedback.push("❌ Entropy too low - very weak password".to_string());
        points -= 2;
    } else if entropy >= 80.0 {
        feedback.push("✓ Excellent entropy - very strong!".to_string());
        points += 2;
    } else if entropy >= 60.0 {
        feedback.push("✓ Good entropy - strong password".to_string());
        points += 1;
    }
    
    // Calculate final score (0-5)
    let score = if points <= 0 {
        0
    } else if points >= 10 {
        5
    } else if points >= 8 {
        4
    } else if points >= 6 {
        3
    } else if points >= 4 {
        2
    } else {
        1
    };
    
    // Add final assessment
    if feedback.is_empty() || score >= 4 {
        if !feedback.iter().any(|f| f.contains("Strong") || f.contains("Excellent")) {
            feedback.push("✓ This is a strong password!".to_string());
        }
    }
    
    PasswordStrength {
        score,
        entropy,
        feedback,
    }
}

/// Check for 3+ repeated characters
fn has_repeated_chars(password: &str) -> bool {
    let chars: Vec<char> = password.chars().collect();
    
    if chars.len() < 3 {
        return false;
    }
    
    for window in chars.windows(3) {
        if window[0] == window[1] && window[1] == window[2] {
            return true;
        }
    }
    
    false
}

/// Calculate estimated crack time - FIXED
pub fn calculate_crack_time(entropy: f64) -> String {
    // Modern GPU can do ~10 billion guesses/second for fast hashes (MD5)
    // Using more realistic 1 billion for mixed attacks
    let guesses_per_second = 1_000_000_000.0;
    let possible_combinations = 2_f64.powf(entropy);
    
    // Average case: find password after trying half the space
    let seconds = possible_combinations / (2.0 * guesses_per_second);
    
    if seconds < 0.001 {
        "Instantly ⚡".to_string()
    } else if seconds < 1.0 {
        format!("{:.0} milliseconds", seconds * 1000.0)
    } else if seconds < 60.0 {
        format!("{:.1} seconds", seconds)
    } else if seconds < 3600.0 {
        format!("{:.1} minutes", seconds / 60.0)
    } else if seconds < 86400.0 {
        format!("{:.1} hours", seconds / 3600.0)
    } else if seconds < 2592000.0 {  // 30 days
        format!("{:.1} days", seconds / 86400.0)
    } else if seconds < 31536000.0 {  // 1 year
        format!("{:.1} months", seconds / 2592000.0)
    } else if seconds < 3153600000.0 {  // 100 years
        format!("{:.1} years", seconds / 31536000.0)
    } else if seconds < 31536000000.0 {  // 1000 years
        format!("{:.0} centuries", seconds / (31536000.0 * 100.0))
    } else if seconds < 31536000000000.0 {  // 1 million years
        format!("{:.0} thousand years", seconds / (31536000.0 * 1000.0))
    } else {
        format!("{:.2e} years 🌌", seconds / 31536000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_entropy_calculation() {
        let simple = calculate_entropy("aaaaaaaa");
        let complex = calculate_entropy("Aa1!Bb2@");
        
        assert!(complex > simple);
        println!("Simple entropy: {}, Complex entropy: {}", simple, complex);
    }
    
    #[test]
    fn test_weak_password() {
        let strength = analyze_password("password123");
        println!("password123: score={}, entropy={}", strength.score, strength.entropy);
        assert!(strength.score <= 2, "Common password should score very low");
    }
    
    #[test]
    fn test_strong_password() {
        let strength = analyze_password("Xk9#mP2$qL7@nR4!");
        println!("Xk9#mP2$qL7@nR4!: score={}, entropy={}", strength.score, strength.entropy);
        assert!(strength.score >= 4, "Strong password should score high");
        assert!(strength.entropy > 80.0);
    }
    
    #[test]
    fn test_medium_password() {
        let strength = analyze_password("Test1234!");
        println!("Test1234!: score={}, entropy={}", strength.score, strength.entropy);
        assert!(strength.score >= 2 && strength.score <= 3);
    }
    
    #[test]
    fn test_repeated_chars() {
        assert!(has_repeated_chars("aaa"));
        assert!(has_repeated_chars("test111"));
        assert!(!has_repeated_chars("test12"));
    }
    
    #[test]
    fn test_crack_time_accuracy() {
        // Low entropy - should be fast
        let time1 = calculate_crack_time(20.0);
        println!("20 bits: {}", time1);
        assert!(time1.contains("seconds") || time1.contains("minutes") || time1.contains("Instantly"));
        
        // Medium entropy
        let time2 = calculate_crack_time(50.0);
        println!("50 bits: {}", time2);
        
        // High entropy - should be very long
        let time3 = calculate_crack_time(80.0);
        println!("80 bits: {}", time3);
        assert!(time3.contains("years") || time3.contains("centuries"));
    }
}
