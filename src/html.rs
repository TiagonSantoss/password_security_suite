/// Return the complete HTML for the application
pub fn get_html() -> String {
    r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Password Security Suite</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Roboto', 'Oxygen', 'Ubuntu', sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            padding: 20px;
        }
        .container {
            max-width: 900px;
            margin: 0 auto;
            background: white;
            border-radius: 20px;
            padding: 40px;
            box-shadow: 0 20px 60px rgba(0,0,0,0.3);
        }
        h1 {
            color: #333;
            margin-bottom: 10px;
            font-size: 2.5em;
            text-align: center;
        }
        .subtitle {
            color: #666;
            margin-bottom: 40px;
            text-align: center;
            font-size: 1.1em;
        }
        .section {
            margin-bottom: 30px;
            padding: 25px;
            background: #f8f9fa;
            border-radius: 15px;
        }
        h2 {
            color: #667eea;
            margin-bottom: 20px;
            font-size: 1.5em;
        }
        .input-group {
            margin-bottom: 20px;
        }
        label {
            display: block;
            margin-bottom: 8px;
            font-weight: 600;
            color: #555;
        }
        .slider-container {
            display: flex;
            align-items: center;
            gap: 15px;
        }
        input[type="range"] {
            flex: 1;
            height: 6px;
            border-radius: 3px;
            -webkit-appearance: none;
            background: #ddd;
        }
        input[type="range"]::-webkit-slider-thumb {
            -webkit-appearance: none;
            width: 20px;
            height: 20px;
            border-radius: 50%;
            background: #667eea;
            cursor: pointer;
        }
        .length-display {
            font-size: 1.5em;
            font-weight: bold;
            color: #667eea;
            min-width: 50px;
            text-align: center;
        }
        .options {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
            gap: 15px;
            margin-bottom: 20px;
        }
        .checkbox-label {
            display: flex;
            align-items: center;
            gap: 10px;
            cursor: pointer;
            padding: 12px;
            background: white;
            border-radius: 8px;
            border: 2px solid #dee2e6;
            transition: all 0.3s;
        }
        .checkbox-label:hover {
            border-color: #667eea;
            background: #f8f9ff;
        }
        input[type="checkbox"] {
            width: 20px;
            height: 20px;
            cursor: pointer;
        }
        input[type="text"], input[type="password"] {
            width: 100%;
            padding: 15px;
            border: 2px solid #dee2e6;
            border-radius: 10px;
            font-size: 1em;
            transition: border 0.3s;
        }
        input:focus {
            outline: none;
            border-color: #667eea;
            box-shadow: 0 0 0 3px rgba(102, 126, 234, 0.1);
        }
        button {
            width: 100%;
            padding: 15px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            border: none;
            border-radius: 10px;
            font-size: 1.1em;
            cursor: pointer;
            transition: transform 0.2s;
            font-weight: 600;
        }
        button:hover {
            transform: translateY(-2px);
        }
        button:active {
            transform: translateY(0);
        }
        .result {
            margin-top: 20px;
            padding: 20px;
            background: white;
            border-radius: 10px;
            border-left: 4px solid #667eea;
        }
        .password-display {
            font-family: 'Courier New', monospace;
            font-size: 1.3em;
            padding: 15px;
            background: #f8f9fa;
            border-radius: 8px;
            word-break: break-all;
            margin: 15px 0;
            position: relative;
        }
        .copy-btn {
            position: absolute;
            top: 10px;
            right: 10px;
            padding: 8px 15px;
            background: #667eea;
            color: white;
            border: none;
            border-radius: 5px;
            cursor: pointer;
            font-size: 0.9em;
            width: auto;
        }
        .copy-btn:hover {
            background: #5568d3;
        }
        .strength-meter {
            height: 12px;
            background: #e9ecef;
            border-radius: 6px;
            overflow: hidden;
            margin: 15px 0;
        }
        .strength-bar {
            height: 100%;
            transition: width 0.5s ease, background 0.5s ease;
        }
        .metrics {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
            gap: 15px;
            margin: 15px 0;
        }
        .metric {
            padding: 15px;
            background: #f8f9fa;
            border-radius: 8px;
            text-align: center;
        }
        .metric-label {
            font-size: 0.85em;
            color: #6c757d;
            margin-bottom: 5px;
        }
        .metric-value {
            font-size: 1.3em;
            font-weight: bold;
            color: #333;
        }
        .feedback {
            margin-top: 15px;
            padding: 15px;
            background: #fff3cd;
            border-left: 4px solid #ffc107;
            border-radius: 5px;
        }
        .feedback.positive {
            background: #d4edda;
            border-left-color: #28a745;
        }
        .feedback.critical {
            background: #f8d7da;
            border-left-color: #dc3545;
        }
        .feedback-title {
            font-weight: bold;
            margin-bottom: 10px;
        }
        .feedback-item {
            padding: 8px 0;
            color: #555;
        }
        .info-box {
            background: linear-gradient(135deg, #e3f2fd 0%, #e8eaf6 100%);
            border-left: 4px solid #2196F3;
            padding: 20px;
            margin: 20px 0;
            border-radius: 10px;
        }
        .info-box h3 {
            color: #1565C0;
            margin-bottom: 10px;
        }
        @media (max-width: 768px) {
            .container {
                padding: 20px;
            }
            h1 {
                font-size: 2em;
            }
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>🔐 Password Security Suite</h1>
        <p class="subtitle">Generate cryptographically secure passwords and analyze their strength</p>
        
        <div class="info-box">
            <h3>🎯 About This Tool</h3>
            <p>This application helps you create and evaluate strong passwords using entropy analysis, pattern detection, and crack time estimation.</p>
        </div>
        
        <div class="section">
            <h2>🎲 Generate Password</h2>
            <div class="input-group">
                <label for="length">Password Length</label>
                <div class="slider-container">
                    <input type="range" id="length" min="4" max="64" value="16" oninput="updateLengthDisplay(this.value)">
                    <span class="length-display" id="lengthValue">16</span>
                </div>
            </div>
            <div class="options">
                <label class="checkbox-label">
                    <input type="checkbox" id="lowercase" checked>
                    <span>Lowercase (a-z)</span>
                </label>
                <label class="checkbox-label">
                    <input type="checkbox" id="uppercase" checked>
                    <span>Uppercase (A-Z)</span>
                </label>
                <label class="checkbox-label">
                    <input type="checkbox" id="numbers" checked>
                    <span>Numbers (0-9)</span>
                </label>
                <label class="checkbox-label">
                    <input type="checkbox" id="symbols" checked>
                    <span>Symbols (!@#$)</span>
                </label>
            </div>
            <button onclick="generatePassword()">🔑 Generate Secure Password</button>
            <div id="generateResult"></div>
        </div>
        
        <div class="section">
            <h2>🔍 Analyze Password</h2>
            <div class="input-group">
                <label for="analyzeInput">Enter a password to check its security:</label>
                <input type="password" id="analyzeInput" placeholder="Type or paste your password here">
            </div>
            <button onclick="analyzePassword()">🛡️ Analyze Security</button>
            <div id="analyzeResult"></div>
        </div>
        
        <div class="section">
            <h2>🌐 Check Data Breaches (HIBP)</h2>
            <div class="input-group">
                <label for="pwnedInput">Check if your password has been exposed in data breaches:</label>
                <input type="password" id="pwnedInput" placeholder="Enter password to check">
            </div>
            <button onclick="checkPwned()">🔎 Check Breach Database</button>
            <div id="pwnedResult"></div>
        </div>
        
        <div class="section">
            <h2>⚔️ Simulate Attack</h2>
            <div class="input-group">
                <label for="bruteforceInput">Test how quickly your password can be cracked:</label>
                <input type="password" id="bruteforceInput" placeholder="Enter password to test">
                <p style="color: #6c757d; font-size: 0.9em; margin-top: 5px;">
                    ⚠️ Note: Brute force only works on short passwords (≤8 chars). Longer passwords will be tested with dictionary attacks.
                </p>
            </div>
            <button onclick="simulateAttack()">⚔️ Simulate Attack</button>
            <div id="attackResult"></div>
        </div>
    </div>
    
    <script>
        function updateLengthDisplay(value) {
            document.getElementById('lengthValue').textContent = value;
        }
        
        async function generatePassword() {
            const config = {
                length: parseInt(document.getElementById('length').value),
                use_lowercase: document.getElementById('lowercase').checked,
                use_uppercase: document.getElementById('uppercase').checked,
                use_numbers: document.getElementById('numbers').checked,
                use_symbols: document.getElementById('symbols').checked,
            };
            
            try {
                const response = await fetch('/api/generate', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify(config)
                });
                
                const data = await response.json();
                
                if (response.ok) {
                    displayResult('generateResult', data.password, data.strength, data.crack_time, true);
                } else {
                    alert(data.error || 'Error generating password');
                }
            } catch (error) {
                alert('Network error: ' + error.message);
            }
        }
        
        async function analyzePassword() {
            const password = document.getElementById('analyzeInput').value;
            
            if (!password) {
                alert('Please enter a password to analyze');
                return;
            }
            
            try {
                const response = await fetch('/api/analyze', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ password })
                });
                
                const data = await response.json();
                
                if (response.ok) {
                    displayResult('analyzeResult', password, data.strength, data.crack_time, false);
                } else {
                    alert(data.error || 'Error analyzing password');
                }
            } catch (error) {
                alert('Network error: ' + error.message);
            }
        }
        
        function copyToClipboard(text) {
            navigator.clipboard.writeText(text).then(() => {
                alert('✅ Password copied to clipboard!');
            }).catch(err => {
                alert('❌ Failed to copy password');
            });
        }
        
        function displayResult(elementId, password, strength, crackTime, showCopy) {
            const colors = ['#dc3545', '#fd7e14', '#ffc107', '#28a745', '#20c997'];
            const labels = ['Very Weak', 'Weak', 'Fair', 'Good', 'Strong'];
            const color = colors[strength.score] || colors[0];
            const label = labels[strength.score] || labels[0];
            
            const copyButton = showCopy ? 
                `<button class="copy-btn" onclick="copyToClipboard(\`${password}\`)">📋 Copy</button>` : '';
            
            const feedbackClass = strength.score >= 4 ? 'positive' : (strength.score <= 1 ? 'critical' : '');
            
            const html = `
                <div class="result">
                    <div class="password-display">
                        ${password}
                        ${copyButton}
                    </div>
                    <div class="strength-meter">
                        <div class="strength-bar" style="width: ${strength.score * 20}%; background: ${color}"></div>
                    </div>
                    <div class="metrics">
                        <div class="metric">
                            <div class="metric-label">Strength</div>
                            <div class="metric-value" style="color: ${color}">${label}</div>
                        </div>
                        <div class="metric">
                            <div class="metric-label">Score</div>
                            <div class="metric-value">${strength.score}/5</div>
                        </div>
                        <div class="metric">
                            <div class="metric-label">Entropy</div>
                            <div class="metric-value">${strength.entropy.toFixed(1)} bits</div>
                        </div>
                        <div class="metric">
                            <div class="metric-label">Crack Time</div>
                            <div class="metric-value">${crackTime}</div>
                        </div>
                    </div>
                    <div class="feedback ${feedbackClass}">
                        <div class="feedback-title">Security Analysis:</div>
                        ${strength.feedback.map(f => `<div class="feedback-item">${f}</div>`).join('')}
                    </div>
                </div>
            `;
            
            document.getElementById(elementId).innerHTML = html;
        }
    </script>
</body>
</html>
    "#.to_string()
}

