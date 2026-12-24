$ErrorActionPreference='Stop'
 [Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
 function Get-KosField($s){if($s -and $s.Trim() -notmatch '^(Unknown|None|N/A|Default string|To be filled by O.E.M.|0+|F+)$'){$s.Trim()}}
 function Get-KosRate($n){if($n -and $n -notin @(65535,4294967295)){[uint32]$n}else{0}}
 $items=@(Get-CimInstance Win32_PhysicalMemory | ForEach-Object {
 $legacy=$_.MemoryType
 $type=switch($_.SMBIOSMemoryType){24{'DDR3'} 26{'DDR4'} 34{'DDR5'} default{if($legacy -eq 24){'DDR3'}}}
 [PSCustomObject]@{Slot=(Get-KosField $_.DeviceLocator);Manufacturer=(Get-KosField $_.Manufacturer);Model=(Get-KosField $_.PartNumber);Serial=(Get-KosField $_.SerialNumber);Type=$type;Capacity=[uint64]$_.Capacity;Rated=(Get-KosRate $_.Speed);Configured=(Get-KosRate $_.ConfiguredClockSpeed)}
 })
 ConvertTo-Json -Compress -InputObject $items
