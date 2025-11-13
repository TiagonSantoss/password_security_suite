# 🔐 Password Security Suite

A comprehensive web-based password security toolkit built with Rust and Actix-web. This educational tool helps you understand password security through real-world attack simulations and breach checking.

## ✨ Features

### 1. **Password Generator**
- Cryptographically secure random generation
- Customizable length (4-64 characters)
- Character type selection (uppercase, lowercase, numbers, symbols)
- Real-time entropy calculation

### 2. **Security Analysis**
- Comprehensive strength scoring (0-5)
- Entropy measurement (bits of randomness)
- Pattern detection (sequential chars, repeated chars)
- Dictionary word detection
- Estimated crack time calculation

### 3. **Have I Been Pwned Integration** 🆕
- Check if your password appears in known data breaches
- Uses k-anonymity model (only sends first 5 chars of hash)
- Queries 11+ billion compromised passwords
- Privacy-preserving API calls

### 4. **Attack Simulation** 🆕
- **Dictionary Attack**: Tests against 35+ common passwords and variations
- **Brute Force Attack**: Real computational attempt to crack passwords
- Performance metrics (attempts/second)
- Educational demonstration of attack methods

## 🚀 Quick Start

### Prerequisites
- Rust 1.75+ installed ([rustup.rs](https://rustup.rs))
- Internet connection (for HIBP API)

### Installation

```bash
# Clone or create project
cargo new password_suite
cd password_suite

# Copy all source files to:
# src/main.rs
# src/models.rs
# src/password.rs
# src/analysis.rs
# src/handlers.rs
# src/html.rs
# src/hibp.rs
# src/bruteforce.rs

# Update Cargo.toml with dependencies
```

### Run

```bash
cargo run
```

Open your browser to: **http://127.0.0.1:8080**

## 📚 How It Works

### Password Generation
```rust
// Uses cryptographically secure RNG
let mut rng = rand::thread_rng();
let password: String = (0..length)
    .map(|_| charset[rng.gen_range(0..charset.len())])
    .collect();
```

### Entropy Calculation
```
Entropy = length × log₂(charset_size)

Example: "Xk9#mP2$" (8 chars, 94 charset)
Entropy = 8 × log₂(94) = 52.4 bits
Combinations = 2^52.4 ≈ 5.7 trillion
```

### Have I Been Pwned Check
1. Hash password with SHA-1
2. Send first 5 chars to API (k-anonymity)
3. Receive all hashes starting with those 5 chars
4. Check locally if full hash matches
5. **Your password never leaves your computer in plain text!**

### Brute Force Simulation
```rust
// Tries all combinations: a, b, c, ..., aa, ab, ac, ...
for length in 1..=max_length {
    for combination in all_combinations(length) {
        if combination == target {
            return CRACKED;
        }
    }
}
```

## 🎯 Usage Examples

### Test Weak Passwords
Try these to see them get cracked:
- `password` - Found in dictionary instantly
- `123456` - Sequential pattern, breached millions of times
- `Welcome1` - Common variation, cracked in dictionary attack

### Test Strong Passwords
Try these to see high security scores:
- `Xk9#mP2$qL7@nR4!` - 16 chars, all types, 105+ bits entropy
- `correct-horse-battery-staple` - Long passphrase, high entropy

### Check HIBP Database
- `password123` - Found 2,417,386 times in breaches!
- `qwerty` - Found 3,912,816 times
- Your unique password - Hopefully never found!

## 🔬 Technical Details

### Security Measures
- **Cryptographic RNG**: Uses OS-provided randomness
- **K-Anonymity**: HIBP queries preserve privacy
- **No Storage**: Passwords never saved or logged
- **Client-Side Option**: Can run analysis in browser

### Performance
- **Password Generation**: ~100 microseconds
- **Analysis**: <1 millisecond
- **HIBP Check**: ~200-500 milliseconds (network dependent)
- **Brute Force**: 50,000-200,000 attempts/second (depends on CPU)

### Limitations
- Brute force only practical for passwords ≤8 characters
- HIBP requires internet connection
- Crack time estimates assume fast hash (MD5)
- Real bcrypt/Argon2 would be 100,000x slower to crack

## 📖 API Endpoints

### POST /api/generate
Generate a new password
```json
Request:
{
  "length": 16,
  "use_lowercase": true,
  "use_uppercase": true,
  "use_numbers": true,
  "use_symbols": true
}

Response:
{
  "password": "Xk9#mP2$qL7@nR4!",
  "strength": {
    "score": 5,
    "entropy": 105.23,
    "feedback": ["✓ Excellent character diversity", "✓ Strong password!"]
  },
  "crack_time": "5.2e15 years"
}
```

### POST /api/analyze
Analyze password strength
```json
Request:
{
  "password": "MyP@ssw0rd"
}

Response:
{
  "strength": { ... },
  "crack_time": "14.3 days"
}
```

### POST /api/check-pwned
Check if password is in breaches
```json
Request:
{
  "password": "password123"
}

Response:
{
  "checked": true,
  "is_breached": true,
  "breach_count": 2417386,
  "message": "⚠️ CRITICAL: This password has been seen 2417386 times in data breaches!"
}
```

### POST /api/brute-force
Simulate attack
```json
Request:
{
  "password": "test",
  "max_length": 6,
  "timeout_seconds": 10
}

Response:
{
  "cracked": true,
  "method": "brute_force",
  "attempts": 475255,
  "duration_ms": 2341,
  "attempts_per_second": 202991,
  "password_found": "test",
  "message": "⚠️ CRITICAL: Password cracked via brute force in 475255 attempts (2.341s)!"
}
```

## 🧪 Testing

```bash
# Run all tests
cargo test

# Run specific module tests
cargo test analysis
cargo test bruteforce
cargo test hibp

# Run with output
cargo test -- --nocapture

# Run only HIBP tests (requires internet)
cargo test hibp -- --nocapture
```

## 🎓 Educational Value

This project teaches:
- **Cryptography**: Hashing, entropy, randomness
- **Security**: Attack vectors, defense strategies
- **Web Development**: REST APIs, async programming
- **Rust Programming**: Ownership, async/await, modules
- **Real-World Skills**: HIBP integration, performance optimization

## ⚠️ Important Notes

### This is an Educational Tool
- **NOT for production password storage** (use proper password managers)
- Demonstrates concepts, not a complete security solution
- Brute force is intentionally limited for demonstration

### Privacy
- Passwords analyzed in memory only
- HIBP integration uses k-anonymity
- No analytics or tracking
- No data retention

### Performance Considerations
- Brute force is CPU-intensive
- Limited to prevent server overload
- Timeout prevents infinite loops
- Dictionary attack is much faster

## 🚧 Future Enhancements

Potential additions:
- [ ] Argon2/bcrypt hash cracking comparison
- [ ] Rainbow table demonstration
- [ ] Password manager integration
- [ ] Multi-language support
- [ ] Mobile-responsive UI
- [ ] Dark mode
- [ ] Export security reports
- [ ] Password history tracking
- [ ] Passphrase generation
- [ ] Rate limiting for API

## 📝 License

MIT License - Feel free to use for learning and education

## 🤝 Contributing

This is an educational project. Feel free to:
- Fork and experiment
- Add new features
- Improve algorithms
- Submit pull requests

## 🙏 Acknowledgments

- [Have I Been Pwned](https://haveibeenpwned.com/) by Troy Hunt
- [Actix-web](https://actix.rs/) framework
- [OWASP](https://owasp.org/) password guidelines
- Rust community for amazing tools

## 📞 Support

For questions about:
- **Rust Programming**: [Rust Users Forum](https://users.rust-lang.org/)
- **Security Concepts**: [OWASP](https://owasp.org/)
- **This Project**: Open an issue on GitHub

---

**Built with ❤️ and 🦀 Rust**

Remember: The best password is one you don't have to remember. Use a password manager!
