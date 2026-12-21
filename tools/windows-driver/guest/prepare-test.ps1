# The setup of a new Windows VM (docs/platforms/vm-windows.md). `ryn-windows fresh`
# runs it as SYSTEM through the Incus agent: the screen does not sleep or lock, and no
# prompt of Windows stands over the windows of a check.
powercfg /change standby-timeout-ac 0
powercfg /change monitor-timeout-ac 0
powercfg /change hibernate-timeout-ac 0
New-Item -ItemType Directory -Force -Path C:\work | Out-Null
# No lock screen, no screen saver.
New-Item -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Personalization" -Force | Out-Null
Set-ItemProperty -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Personalization" -Name NoLockScreen -Value 1
New-Item -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Control Panel\Desktop" -Force | Out-Null
Set-ItemProperty -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Control Panel\Desktop" -Name ScreenSaveActive -Value "0"
# No tips and no "finish setting up" pages after the first logon.
New-Item -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent" -Force | Out-Null
Set-ItemProperty -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent" -Name DisableWindowsConsumerFeatures -Value 1
Set-ItemProperty -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent" -Name DisableSoftLanding -Value 1
# Long paths: the paths of the test binaries can be long.
Set-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem" -Name LongPathsEnabled -Value 1
# The tree, the copies, and the programs of the builds (C:\var\target-windows...): Defender
# reads each new program before it starts, and the test runs start hundreds.
Add-MpPreference -ExclusionPath "C:\work", "C:\var"
# A page file of 16 GB: with the page file of Windows (2.4 GB beside 16 GiB), a test run
# took all the memory, and the agent of the VM stopped answering. It takes effect after a
# start; `fresh` restarts the VM.
$system = Get-CimInstance Win32_ComputerSystem
if ($system.AutomaticManagedPagefile) {
    Set-CimInstance -InputObject $system -Property @{ AutomaticManagedPagefile = $false }
}
$page = Get-CimInstance Win32_PageFileSetting -ErrorAction SilentlyContinue | Where-Object { $_.Name -like "C:*" }
if (-not $page) { $page = New-CimInstance -ClassName Win32_PageFileSetting -Property @{ Name = "C:\pagefile.sys" } }
Set-CimInstance -InputObject $page -Property @{ InitialSize = 16384; MaximumSize = 16384 }
Write-Output "prepare: done"
