# Writes the license texts of everything built into the app: pwsh scripts/licenses.ps1 <output file>
param([Parameter(Mandatory)][string]$Out)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
function Read-Text($file) { [IO.File]::ReadAllText($file).Replace("`r`n", "`n").Trim() }

$meta = cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc --manifest-path "$root/Cargo.toml" | ConvertFrom-Json -AsHashtable
$nodes = @{}
foreach ($n in $meta.resolve.nodes) { $nodes[$n.id] = $n }
$linked = [Collections.Generic.HashSet[string]]::new()
$next = [Collections.Generic.Stack[string]]::new()
$next.Push(($meta.packages | Where-Object { $_.name -eq 'zoom75-manager' }).id)
while ($next.Count) {
    $id = $next.Pop()
    if (-not $linked.Add($id)) { continue }
    foreach ($d in $nodes[$id].deps) { if ($d.dep_kinds | Where-Object { $null -eq $_.kind }) { $next.Push($d.pkg) } }
}

$fonts = @(
    @{ name = 'Gen Interface JP 0.8.1 (cut to Latin and JIS X 0208)'; license = 'OFL-1.1'; url = 'https://github.com/yamatoiizuka/gen-interface-jp'; file = 'GenInterfaceJP-LICENSE.txt' }
    @{ name = 'Martian Mono'; license = 'OFL-1.1'; url = 'https://github.com/evilmartians/mono'; file = 'MartianMono-LICENSE.txt' }
) | ForEach-Object { $_.texts = @(Read-Text "$root/app/assets/fonts/$($_.file)"); $_ }
# The sources that the keyboard's protocol was learned from.
$references = 'craigsblackie/zoom75-linux', 'MHooijberg/Zoom75-Wireless-Firmware' | ForEach-Object {
    @{ name = "$_ (protocol reference)"; license = 'MIT'; url = "https://github.com/$_"; texts = @(Read-Text "$root/licenses/reference-$(Split-Path $_ -Leaf).txt") }
}
# Some crates are published without their license file. licenses/<start of the crate's name>.txt holds a copy from their repository.
$copies = Get-ChildItem "$root/licenses" -Exclude reference-*
$crates = $meta.packages | Where-Object { $linked.Contains($_.id) -and $_.source } | ForEach-Object {
    $files = Get-ChildItem (Split-Path $_.manifest_path) -File | Where-Object Name -Match '^(licen[cs]e|copying|notice|unlicense)'
    if (-not $files) { $name = $_.name; $files = $copies | Where-Object { $name.StartsWith($_.BaseName) } }
    @{ name = "$($_.name) $($_.version)"; license = $_.license; url = $_.repository; texts = @($files | ForEach-Object { Read-Text $_.FullName }) }
}

$all = @($fonts) + @($references) + @($crates)
$users = [Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
foreach ($p in $all) { foreach ($t in $p.texts) { $users[$t] = @($users[$t]) + $p.name | Where-Object { $_ } } }
$list = ($all | ForEach-Object { "$($_.name)`n  $($_.license ?? 'see its license text')`n  $($_.url)" }) -join "`n"
$bodies = ($users.GetEnumerator() | ForEach-Object { "$('=' * 78)`n$(@($_.Value) -join ', ')`n$('-' * 78)`n$($_.Key)" }) -join "`n`n"
[IO.File]::WriteAllText([IO.Path]::GetFullPath($Out, $PWD.Path), "ZOOM75 Manager includes the following software.`n`n$list`n`n$bodies`n")
$bare = @($all | Where-Object { -not $_.texts.Count })
if ($bare) { throw "no license text for $(($bare | ForEach-Object { "$($_.name) ($($_.license), $($_.url))" }) -join ', ')" }
"$($all.Count) packages"
