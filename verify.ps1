# DBView Week 1 Verification Script
Write-Host "=== DBView Week 1 Verification Test ===" -ForegroundColor Cyan
Write-Host ""

$passed = 0
$failed = 0

# Test 1: Project Structure
Write-Host "[Test 1] Project Structure" -ForegroundColor Yellow
$dirs = @("src", "src/db", "src/models", "src/tui", "examples")
foreach ($dir in $dirs) {
    if (Test-Path $dir) {
        Write-Host "  OK: $dir" -ForegroundColor Green
        $passed++
    } else {
        Write-Host "  FAIL: $dir missing" -ForegroundColor Red
        $failed++
    }
}

# Test 2: Source Files
Write-Host "`n[Test 2] Source Files" -ForegroundColor Yellow
$files = @(
    "src/main.rs",
    "src/db/connector.rs",
    "src/db/sqlite.rs",
    "src/models/schema.rs",
    "src/tui/app.rs",
    "src/tui/ui.rs",
    "src/tui/diagram.rs"
)
foreach ($file in $files) {
    if (Test-Path $file) {
        Write-Host "  OK: $file" -ForegroundColor Green
        $passed++
    } else {
        Write-Host "  FAIL: $file missing" -ForegroundColor Red
        $failed++
    }
}

# Test 3: Compilation
Write-Host "`n[Test 3] Compilation" -ForegroundColor Yellow
Write-Host "  Running: cargo check..."
$null = cargo check 2>&1
if ($LASTEXITCODE -eq 0) {
    Write-Host "  OK: Compilation successful" -ForegroundColor Green
    $passed++
} else {
    Write-Host "  FAIL: Compilation failed" -ForegroundColor Red
    $failed++
}

# Test 4: Demo Database
Write-Host "`n[Test 4] Demo Database" -ForegroundColor Yellow
if (Test-Path "demo.db") {
    $size = [math]::Round((Get-Item "demo.db").Length / 1KB, 2)
    Write-Host "  OK: demo.db exists ($size KB)" -ForegroundColor Green
    $passed++
} else {
    Write-Host "  WARN: demo.db missing, creating..." -ForegroundColor Yellow
    $null = cargo run --example create_demo 2>&1
    if (Test-Path "demo.db") {
        Write-Host "  OK: demo.db created" -ForegroundColor Green
        $passed++
    } else {
        Write-Host "  FAIL: demo.db creation failed" -ForegroundColor Red
        $failed++
    }
}

# Test 5: Binaries
Write-Host "`n[Test 5] Executable Binaries" -ForegroundColor Yellow
if (Test-Path "target/debug/dbview.exe") {
    $size = [math]::Round((Get-Item "target/debug/dbview.exe").Length / 1MB, 2)
    Write-Host "  OK: Debug binary ($size MB)" -ForegroundColor Green
    $passed++
}
if (Test-Path "target/release/dbview.exe") {
    $size = [math]::Round((Get-Item "target/release/dbview.exe").Length / 1MB, 2)
    Write-Host "  OK: Release binary ($size MB)" -ForegroundColor Green
    $passed++
}

# Test 6: Documentation
Write-Host "`n[Test 6] Documentation" -ForegroundColor Yellow
$docs = @("README.md", "LICENSE", "QUICKSTART.md", "PROGRESS.md")
foreach ($doc in $docs) {
    if (Test-Path $doc) {
        Write-Host "  OK: $doc" -ForegroundColor Green
        $passed++
    } else {
        Write-Host "  FAIL: $doc missing" -ForegroundColor Red
        $failed++
    }
}

# Test 7: CI Configuration
Write-Host "`n[Test 7] CI/CD Configuration" -ForegroundColor Yellow
if (Test-Path ".github/workflows/ci.yml") {
    Write-Host "  OK: CI workflow exists" -ForegroundColor Green
    $passed++
} else {
    Write-Host "  FAIL: CI workflow missing" -ForegroundColor Red
    $failed++
}

# Test 8: Code Statistics
Write-Host "`n[Test 8] Code Statistics" -ForegroundColor Yellow
$rustFiles = Get-ChildItem -Path src -Recurse -Filter *.rs
$totalLines = 0
foreach ($file in $rustFiles) {
    $totalLines += (Get-Content $file.FullName | Measure-Object -Line).Lines
}
Write-Host "  Total Rust LOC: $totalLines" -ForegroundColor Cyan
if ($totalLines -gt 1000) {
    Write-Host "  OK: Sufficient code (>1000 lines)" -ForegroundColor Green
    $passed++
}

# Summary
Write-Host "`n" + ("="*50) -ForegroundColor Cyan
Write-Host "VERIFICATION SUMMARY" -ForegroundColor Cyan
Write-Host ("="*50) -ForegroundColor Cyan
Write-Host "Passed: $passed" -ForegroundColor Green
Write-Host "Failed: $failed" -ForegroundColor $(if ($failed -eq 0) { "Green" } else { "Red" })

if ($failed -eq 0) {
    Write-Host "`nSUCCESS: All tests passed!" -ForegroundColor Green
    Write-Host "Week 1 is COMPLETE and VERIFIED" -ForegroundColor Green
    exit 0
} else {
    Write-Host "`nWARNING: Some tests failed" -ForegroundColor Yellow
    exit 1
}

