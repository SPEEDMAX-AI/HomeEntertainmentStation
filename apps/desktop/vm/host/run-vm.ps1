param(
  # Which VM: vm-qa | vm-dev. Two VMs for now; a third is only worth creating when a QA
  # window and a linux-dev repro collide in time - build it then, from the same golden.
  # Each VM boots its own qcow2 overlay in ..\<name>\<name>.qcow2 backed by the golden
  # Arch-Linux-x86_64-basic.qcow2 next to this script, so resetting a VM to the golden
  # state is one file deletion and no 35 GB copy is ever made. The golden is never booted
  # directly and never written.
  [string]$Name = 'vm-qa',
  [switch]$Gui,          # QEMU GTK window with virgl 3D; no keyboard/mouse grab
  [int]$MemoryMB = 0,    # 0 = by name: vm-qa 12288, every other VM 6144
  [int]$Cpus = 0,        # 0 = by name: vm-qa 8, every other VM 6
  [int]$SshPort = 0,     # 0 = by name: vm-qa 2222, vm-dev 2223; other names must pass it
  [switch]$Windowed,     # keep the GTK window instead of full-screen on the VM display
  [switch]$NoGl,         # fall back to plain stdvga (no virgl)
  [switch]$Reset         # delete this VM's overlay first: boot the golden state again
)
$ErrorActionPreference = 'Stop'
$qemu = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
$qemuImg = 'C:\Program Files\qemu\qemu-img.exe'

if ($Name -notmatch '^[A-Za-z0-9][A-Za-z0-9_-]*$') { throw "bad VM name: $Name" }
$base = (Join-Path $PSScriptRoot 'Arch-Linux-x86_64-basic.qcow2') -replace '\\', '/'
if (-not (Test-Path $base)) { throw "golden image missing: $base" }
$isQa = $Name -eq 'vm-qa'
if ($SshPort -le 0) {
  $SshPort = switch ($Name) { 'vm-qa' { 2222 } 'vm-dev' { 2223 } default { 0 } }
}
if ($SshPort -le 0) { throw "no default ssh port for '$Name': pass -SshPort (vm-qa 2222, vm-dev 2223)" }
if ($MemoryMB -le 0) { $MemoryMB = if ($isQa) { 12288 } else { 6144 } }
if ($Cpus -le 0) { $Cpus = if ($isQa) { 8 } else { 6 } }

$vmDir = Join-Path $PSScriptRoot $Name
if (-not (Test-Path $vmDir)) { New-Item -ItemType Directory -Path $vmDir | Out-Null }
$overlay = (Join-Path $vmDir "$Name.qcow2") -replace '\\', '/'

$running = @(Get-CimInstance Win32_Process -Filter "Name='qemu-system-x86_64.exe'" |
  Where-Object { $_.CommandLine -like "*$Name.qcow2*" })
if ($running.Count -gt 0) {
  throw "$Name is already running (pid $($running[0].ProcessId)) - stop it first: ssh -p $SshPort arch@127.0.0.1 'sudo systemctl poweroff'"
}

if ($Reset -and (Test-Path $overlay)) {
  Remove-Item -Force $overlay
  Write-Host "reset: dropped the overlay of $Name - it boots the golden state again"
}
if (-not (Test-Path $overlay)) {
  & $qemuImg create -f qcow2 -F qcow2 -b $base $overlay
  if ($LASTEXITCODE -ne 0) { throw "qemu-img create failed for $overlay" }
  Write-Host "created overlay $overlay over $base"
}

if ($Gui) {
  $opts = @('grab-on-hover=off', 'clipboard=on')
  if (-not $Windowed) { $opts += 'full-screen=on' }
  if ($NoGl) {
    $gpu = @('-display', ("gtk," + ($opts -join ',')))
  } else {
    $gpu = @('-vga', 'none', '-device', 'virtio-vga-gl', '-display', ("gtk,gl=on," + ($opts -join ',')))
  }
} else {
  $gpu = @('-display', 'none')
}
$qemuArgs = @(
  '-accel', 'whpx', '-machine', 'q35', '-cpu', 'max',
  '-m', $MemoryMB, '-smp', $Cpus,
  '-drive', "file=$overlay,if=virtio",
  # absolute pointer: QEMU never grabs the mouse
  '-device', 'qemu-xhci,id=xhci',
  '-device', 'usb-tablet,bus=xhci.0',
  '-netdev', "user,id=net0,hostfwd=tcp:127.0.0.1:${SshPort}-:22",
  '-device', 'virtio-net-pci,netdev=net0'
) + $gpu
Write-Host "vm: $Name  ssh: ssh -p $SshPort arch@127.0.0.1  mem: ${MemoryMB}MB cpus: $Cpus"
Write-Host "starting: $qemu $($qemuArgs -join ' ')"
if (-not $Gui) {
  & $qemu @qemuArgs
  return
}

# QEMU's GTK build is only "system DPI aware": on the 200%-scaled VM display it
# draws at the primary monitor's 1.5x and the compositor stretches the result by
# 4/3, so the guest's preferred mode is 1817x1251 instead of the panel's
# 2420x1668, and QEMU then fills the 2420x1668 window by stretching whatever the
# guest framebuffer is. The guest does not live with that aspect: the kiosk pins
# its output to 1920x1080 (guest/tvui-session.sh, R4 #66) and the host screenshot
# is resized to 1920x1080 (capture-vdd.ps1 -ResizeWidth 1920 -ResizeHeight 1080).
# GDK_SCALE cannot change this (GTK takes whole-number scales; 2 gives 908x626).
$proc = Start-Process -FilePath $qemu -ArgumentList $qemuArgs -PassThru
if (-not $Windowed) {
  # Put the window on the dedicated VM monitor as a borderless fullscreen window
  # (move-vm-display.ps1 picks the non-primary "VDD by MTT" display). Only one VM
  # at a time should take that screen (vm-qa); pool VMs run -Windowed.
  try {
    & (Join-Path $PSScriptRoot 'move-vm-display.ps1')
  } catch {
    Write-Warning "could not move the VM window: $_"
  }
}
$proc.WaitForExit()
