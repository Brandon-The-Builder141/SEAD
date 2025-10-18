# SEAD Build Script for Windows
# Creates production-ready installer

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  Building SEAD for Production" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Building frontend..." -ForegroundColor Yellow
npm run build

if ($LASTEXITCODE -ne 0) {
    Write-Host "✗ Frontend build failed" -ForegroundColor Red
    exit 1
}

Write-Host "✓ Frontend built successfully" -ForegroundColor Green
Write-Host ""

Write-Host "Building Tauri application..." -ForegroundColor Yellow
npm run tauri build

if ($LASTEXITCODE -ne 0) {
    Write-Host "✗ Tauri build failed" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "✓ Build complete!" -ForegroundColor Green
Write-Host ""
Write-Host "Installers can be found in:" -ForegroundColor Cyan
Write-Host "  src-tauri\target\release\bundle\" -ForegroundColor White
Write-Host ""
Write-Host "Windows installer (.msi): src-tauri\target\release\bundle\msi\" -ForegroundColor White
Write-Host ""

