param([switch]$Test)
$ErrorActionPreference="Stop"
Set-Location $PSScriptRoot
New-Item -ItemType Directory -Path build -Force | Out-Null
$sysroot=rustc --print sysroot
$lld=Join-Path $sysroot 'lib\rustlib\x86_64-pc-windows-gnu\bin\rust-lld.exe'
if(Test-Path $lld){
  foreach($file in @('win.rs','paint.rs')){
    $source=Get-Content -LiteralPath $file -Raw
    foreach($group in [regex]::Matches($source,'(?s)#\[link\(name\s*=\s*"(\w+)",\s*kind\s*=\s*"dylib"\)\]\s*extern\s*"system"\s*\{(.*?)\}')){
      $lib=$group.Groups[1].Value
      $functions=[regex]::Matches($group.Groups[2].Value,'fn\s+(\w+)\(') | ForEach-Object {$_.Groups[1].Value}
      @("LIBRARY $lib.dll","EXPORTS")+$functions | Set-Content -Encoding ascii "build\$lib.def"
      & $lld -flavor link /lib /machine:x64 "/def:build\$lib.def" "/out:build\lib$lib.a"
      if ($LASTEXITCODE) {throw "Import library generation failed"}
    }
  }
}
if ($Test) {
  rustc --edition 2021 -L build --test bt_probe.rs -o build\tests.exe
  if ($LASTEXITCODE) {throw "Test build failed"}
  & .\build\tests.exe
  if ($LASTEXITCODE) {throw "Tests failed"}
}
rustc --edition 2021 -L build -C opt-level=0 -C panic=abort -C strip=symbols -C codegen-units=1 bt_probe.rs -o work\bt_probe.exe
if ($LASTEXITCODE) {throw "Build failed"}


