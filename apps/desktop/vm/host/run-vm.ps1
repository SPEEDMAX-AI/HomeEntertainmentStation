param(
  [switch]$Gui,          # QEMU GTK window (fullscreen desktop) with virgl 3D; no keyboard/mouse grab
  [int]$MemoryMB = 12288,
  [int]$Cpus = 8,
  [int]$SshPort = 2222,
  [switch]$Windowed,     # keep the GTK window instead of full-screen on the VM display
  [switch]$NoGl          # fall back to plain stdvga (no virgl)
)
$ErrorActionPreference = 'Stop'
$qemu = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
$disk = (Join-Path $PSScriptRoot 'Arch-Linux-x86_64-basic.qcow2') -replace '\\', '/'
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
  '-drive', "file=$disk,if=virtio",
  # absolute pointer: QEMU never grabs the mouse
  '-device', 'qemu-xhci,id=xhci',
  '-device', 'usb-tablet,bus=xhci.0',
  '-netdev', "user,id=net0,hostfwd=tcp:127.0.0.1:${SshPort}-:22",
  '-device', 'virtio-net-pci,netdev=net0'
) + $gpu
Write-Host "starting: $qemu $($qemuArgs -join ' ')"
if (-not $Gui) {
  & $qemu @qemuArgs
  return
}

# QEMU's GTK build is only "system DPI aware": on the 200%-scaled VM display it
# draws at the primary monitor's 1.5x and the compositor stretches the result by
# 4/3, so the guest sees 1817x1251 instead of the panel's 2420x1668. GDK_SCALE
# cannot fix that (GTK takes whole-number scales; 2 gives 908x626), so the shell
# layout has to cope with the aspect the guest actually gets.
$proc = Start-Process -FilePath $qemu -ArgumentList $qemuArgs -PassThru
if (-not $Windowed) {
  # Put the window on the dedicated VM monitor as a borderless fullscreen window
  # (move-vm-display.ps1 picks the non-primary "VDD by MTT" display).
  try {
    & (Join-Path $PSScriptRoot 'move-vm-display.ps1')
  } catch {
    Write-Warning "could not move the VM window: $_"
  }
}
$proc.WaitForExit()

