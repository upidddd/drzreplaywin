# irm https://github.com/@REPO@/releases/latest/download/install.ps1 | iex
# a scriptblock of its own: iex runs in the caller's session, the preferences below must not stay in it
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'      # the progress bar makes downloads 10x slower in Windows PowerShell
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12   # Tls12 added, the caller's other protocols stay

    if (-not [Environment]::Is64BitOperatingSystem) {
        Write-Host 'DrzReplayWIN needs 64-bit Windows.' -ForegroundColor Red
        return
    }

    $url = 'https://github.com/@REPO@/releases/latest/download/DrzReplayWIN-Setup.exe'
    $setup = Join-Path $env:TEMP 'DrzReplayWIN-Setup.exe'
    $updating = Test-Path (Join-Path $env:LOCALAPPDATA 'Programs\DrzReplayWIN\DrzReplayWIN.exe')

    Write-Host 'Downloading DrzReplayWIN...'
    try {
        Invoke-WebRequest -Uri $url -OutFile $setup -UseBasicParsing
    } catch {
        Write-Host "Download failed: $($_.Exception.Message)" -ForegroundColor Red
        Write-Host 'Check your connection and try again, or get DrzReplayWIN-Setup.exe from the releases page.'
        return
    }
    Write-Host 'Installing...'
    $p = Start-Process -FilePath $setup -ArgumentList '/SILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CLOSEAPPLICATIONS' -Wait -PassThru
    Remove-Item $setup -ErrorAction SilentlyContinue
    if ($p.ExitCode -ne 0) {
        Write-Host "Setup failed (code $($p.ExitCode))." -ForegroundColor Red
        return
    }
    if ($updating) {
        Write-Host 'Updated! Settings and clips are kept.' -ForegroundColor Green
    } else {
        Write-Host 'Done! DrzReplayWIN is recording - press Alt+Z to save a replay.' -ForegroundColor Green
    }
}
