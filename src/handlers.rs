use actix_web::{web, HttpResponse};
use crate::models::*;
use crate::password;
use crate::analysis;
use crate::hibp;
use crate::bruteforce;

/// Generate a new password
pub async fn generate(config: web::Json<GenerateRequest>) -> HttpResponse {
    if let Err(e) = config.validate() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": e
        }));
    }
    
    let password = password::generate_password(&config);
    let strength = analysis::analyze_password(&password);
    let crack_time = analysis::calculate_crack_time(strength.entropy);
    
    let response = GenerateResponse {
        password,
        strength,
        crack_time,
    };
    
    HttpResponse::Ok().json(response)
}

/// Analyze an existing password
pub async fn analyze(req: web::Json<AnalyzeRequest>) -> HttpResponse {
    if req.password.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Password cannot be empty"
        }));
    }
    
    let strength = analysis::analyze_password(&req.password);
    let crack_time = analysis::calculate_crack_time(strength.entropy);
    
    HttpResponse::Ok().json(serde_json::json!({
        "strength": strength,
        "crack_time": crack_time,
    }))
}

/// Check if password has been pwned (HIBP API)
pub async fn check_pwned(req: web::Json<AnalyzeRequest>) -> HttpResponse {
    if req.password.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Password cannot be empty"
        }));
    }
    
    match hibp::check_password_breach(&req.password).await {
        Ok(result) => HttpResponse::Ok().json(serde_json::json!({
            "checked": true,
            "is_breached": result.is_breached,
            "breach_count": result.breach_count,
            "message": result.message,
        })),
        Err(e) => HttpResponse::Ok().json(serde_json::json!({
            "checked": false,
            "error": format!("Failed to check breach status: {}", e),
        })),
    }
}

/// Simulate brute force attack
pub async fn brute_force(req: web::Json<BruteForceRequest>) -> HttpResponse {
    if req.password.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Password cannot be empty"
        }));
    }
    
    // Safety limits
    let max_length = req.max_length.unwrap_or(6).min(8); // Cap at 8 chars
    let timeout = req.timeout_seconds.unwrap_or(5).min(30); // Cap at 30 seconds
    
    // First try dictionary attack (fast)
    let dict_result = bruteforce::dictionary_attack(&req.password);
    
    if dict_result.cracked {
        return HttpResponse::Ok().json(serde_json::json!({
            "cracked": true,
            "method": "dictionary",
            "attempts": dict_result.attempts,
            "duration_ms": dict_result.duration.as_millis(),
            "duration_readable": format!("{:.3} seconds", dict_result.duration.as_secs_f64()),
            "password_found": dict_result.word_found,
            "message": format!(
                "⚠️ CRITICAL: Password cracked via dictionary attack in {} attempts ({:.3}s)!",
                dict_result.attempts,
                dict_result.duration.as_secs_f64()
            ),
        }));
    }
    
    // If dictionary fails and password is short enough, try brute force
    if req.password.len() <= max_length {
        let bf_result = bruteforce::brute_force_attack(&req.password, max_length, timeout);
        
        HttpResponse::Ok().json(serde_json::json!({
            "cracked": bf_result.cracked,
            "method": "brute_force",
            "attempts": bf_result.attempts,
            "duration_ms": bf_result.duration.as_millis(),
            "duration_readable": format!("{:.3} seconds", bf_result.duration.as_secs_f64()),
            "attempts_per_second": bf_result.attempts_per_second as u64,
            "password_found": bf_result.password_found,
            "message": if bf_result.cracked {
                format!(
                    "⚠️ CRITICAL: Password cracked via brute force in {} attempts ({:.3}s)!",
                    bf_result.attempts,
                    bf_result.duration.as_secs_f64()
                )
            } else if bf_result.duration.as_secs() >= timeout {
                format!(
                    "✓ Password survived {} attempts in {} seconds (timeout reached)",
                    bf_result.attempts,
                    timeout
                )
            } else {
                format!(
                    "✓ Password not cracked after {} attempts",
                    bf_result.attempts
                )
            },
        }))
    } else {
        // Password too long for brute force
        HttpResponse::Ok().json(serde_json::json!({
            "cracked": false,
            "method": "skipped",
            "message": format!(
                "Password too long ({} chars) for brute force simulation. Dictionary attack also failed. This is good!",
                req.password.len()
            ),
        }))
    }
}

/// Serve the main HTML page
pub async fn index() -> HttpResponse {
    let html = crate::html::get_html();
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(html)
}
