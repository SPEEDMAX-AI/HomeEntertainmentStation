param(
  [string]$VmDir = 'C:\Users\xjttt\vms\arch'
)
# Copy the host-side VM helper scripts from this repo into the VM folder that
# holds the qcow2 image (run-vm.ps1 looks for the disk next to itself).
# The repo copies are the source of truth; run this after editing them.
$ErrorActionPreference = 'Stop'
foreach ($name in 'run-vm.ps1', 'move-vm-display.ps1', 'capture-vdd.ps1', 'ssh.sh') {
  $src = Join-Path $PSScriptRoot $name
  $dst = Join-Path $VmDir $name
  Copy-Item -Path $src -Destination $dst -Force
  Write-Host "copied $name -> $dst"
}
