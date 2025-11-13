use serde::{Deserialize, Serialize};

/// Request from frontend when generating a password
#[derive(Deserialize, Debug)]
pub struct GenerateRequest {
    pub length: usize,
    pub use_uppercase: bool,
    pub use_lowercase: bool,
    pub use_numbers: bool,
    pub use_symbols: bool,
}

impl GenerateRequest {
    /// Validate user input
    pub fn validate(&self) -> Result<(), String> {
        if self.length < 4 {
            return Err("Length must be at least 4 characters".to_string());
        }
        if self.length > 128 {
            return Err("Length cannot exceed 128 characters".to_string());
        }
        if !self.use_lowercase && !self.use_uppercase 
           && !self.use_numbers && !self.use_symbols {
            return Err("Select at least one character type".to_string());
        }
        Ok(())
    }
}

/// Response sent back to frontend with generated password
#[derive(Serialize, Debug)]
pub struct GenerateResponse {
    pub password: String,
    pub strength: PasswordStrength,
    pub crack_time: String,
}

/// Password strength analysis results
#[derive(Serialize, Debug)]
pub struct PasswordStrength {
    pub score: u8,              // 0-5 rating
    pub entropy: f64,           // Bits of randomness
    pub feedback: Vec<String>,  // Suggestions for improvement
}

/// Request for analyzing an existing password
#[derive(Deserialize, Debug)]
pub struct AnalyzeRequest {
    pub password: String,
}

/// Request for brute force attack simulation
#[derive(Deserialize, Debug)]
pub struct BruteForceRequest {
    pub password: String,
    pub max_length: Option<usize>,
    pub timeout_seconds: Option<u64>,
}
