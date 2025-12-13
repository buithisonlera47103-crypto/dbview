# Functional Test: Verify dbview can actually run and load database
Write-Host "=== Functional Test: DBView Runtime Verification ===" -ForegroundColor Cyan
Write-Host ""

# Create a simple test database with known structure
Write-Host "[1] Creating test database..." -ForegroundColor Yellow
$testDb = "test_functional.db"
Remove-Item $testDb -ErrorAction SilentlyContinue

# Create database using Rust
$createScript = @"
use rusqlite::{Connection, Result};

fn main() -> Result<()> {
    let conn = Connection::open("test_functional.db")?;
    
    conn.execute_batch(r#"
        CREATE TABLE test_table (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL
        );
        
        CREATE TABLE related_table (
            id INTEGER PRIMARY KEY,
            test_id INTEGER,
            value TEXT,
            FOREIGN KEY(test_id) REFERENCES test_table(id)
        );
        
        INSERT INTO test_table VALUES (1, 'test1');
        INSERT INTO related_table VALUES (1, 1, 'value1');
    "#)?;
    
    println!("Test database created");
    Ok(())
}
"@

Set-Content -Path "examples/test_db.rs" -Value $createScript
cargo run --example test_db 2>&1 | Out-Null

if (Test-Path $testDb) {
    Write-Host "  OK: Test database created" -ForegroundColor Green
} else {
    Write-Host "  FAIL: Could not create test database" -ForegroundColor Red
    exit 1
}

# Run dbview and capture output
Write-Host "`n[2] Running dbview on test database..." -ForegroundColor Yellow
$output = & ".\target\debug\dbview.exe" $testDb 2>&1 | Out-String

# Verify output
Write-Host "`n[3] Verifying output..." -ForegroundColor Yellow
$tests = @{
    "Database Connection" = ($output -match "Connecting to SQLite database")
    "Schema Loading" = ($output -match "Successfully loaded schema")
    "Table Detection" = ($output -match "2 tables found")
}

$allPassed = $true
foreach ($test in $tests.GetEnumerator()) {
    if ($test.Value) {
        Write-Host "  OK: $($test.Key)" -ForegroundColor Green
    } else {
        Write-Host "  FAIL: $($test.Key)" -ForegroundColor Red
        $allPassed = $false
    }
}

Write-Host "`n[4] Raw output (first 10 lines):" -ForegroundColor Yellow
$output -split "`n" | Select-Object -First 10 | ForEach-Object { Write-Host "  $_" }

# Cleanup
Remove-Item $testDb -ErrorAction SilentlyContinue
Remove-Item "examples/test_db.rs" -ErrorAction SilentlyContinue

Write-Host "`n" + ("="*50) -ForegroundColor Cyan
if ($allPassed) {
    Write-Host "FUNCTIONAL TEST PASSED" -ForegroundColor Green
    Write-Host "DBView successfully loads and displays database schema" -ForegroundColor Green
    exit 0
} else {
    Write-Host "FUNCTIONAL TEST FAILED" -ForegroundColor Red
    exit 1
}

