#requires -Version 7.0
<#
.SYNOPSIS
    MemoryKit 本地轻量门禁（不需要 Rust 工具链）。

.DESCRIPTION
    编译与单元测试以 CI 为准，本脚本只做可以在任何机器上静态完成的检查：
      1. 必需文件是否齐全
      2. 文本编码（UTF-8 无 BOM）与行尾（LF）
      3. workspace 成员目录存在、子 crate 不重复声明版本号
      4. 每个 `mod x;` 都有对应文件
      5. 网络依赖红线（不允许引入 HTTP 客户端）
      6. 单文件行数硬上限 250
      7. i18n 文案表每行三语齐全
      8. 托盘图标包数量与配色表一致
      9. Markdown 相对链接可达
     10. 文档中反引号引用的源码路径存在
     11. tasks.md 状态词合法
     12. Rust 源文件括号平衡（跳过注释/字符串/字符字面量）

.EXAMPLE
    pwsh -File scripts/preflight.ps1
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$failures = [System.Collections.Generic.List[string]]::new()
$warnings = [System.Collections.Generic.List[string]]::new()
function Fail([string]$message) { $failures.Add($message) }
function Warn([string]$message) { $warnings.Add($message) }

function Get-TextFile([string]$path) { [System.IO.File]::ReadAllText($path) }

# 括号平衡检查：跳过注释、字符串、raw string、字符字面量，返回错误描述或 $null。
function Test-BracketBalance([string]$text) {
    $stack = [System.Collections.Generic.Stack[char]]::new()
    $i = 0
    $n = $text.Length
    while ($i -lt $n) {
        $c = $text[$i]
        if ($c -eq '/' -and $i + 1 -lt $n -and $text[$i + 1] -eq '/') {
            while ($i -lt $n -and $text[$i] -ne "`n") { $i++ }
            continue
        }
        if ($c -eq '/' -and $i + 1 -lt $n -and $text[$i + 1] -eq '*') {
            $i += 2
            while ($i + 1 -lt $n -and -not ($text[$i] -eq '*' -and $text[$i + 1] -eq '/')) { $i++ }
            $i += 2
            continue
        }
        if ($c -eq 'r' -and $i + 1 -lt $n -and ($text[$i + 1] -eq '"' -or $text[$i + 1] -eq '#')) {
            $j = $i + 1
            $hashes = 0
            while ($j -lt $n -and $text[$j] -eq '#') { $hashes++; $j++ }
            if ($j -lt $n -and $text[$j] -eq '"') {
                $closing = '"' + ('#' * $hashes)
                $found = $text.IndexOf($closing, $j + 1)
                $i = if ($found -lt 0) { $n } else { $found + $closing.Length }
                continue
            }
        }
        if ($c -eq '"') {
            $i++
            while ($i -lt $n -and $text[$i] -ne '"') {
                if ($text[$i] -eq '\') { $i++ }
                $i++
            }
            $i++
            continue
        }
        if ($c -eq "'" -and $i + 2 -lt $n) {
            if ($text[$i + 2] -eq "'") { $i += 3; continue }
            if ($text[$i + 1] -eq '\') {
                $i += 2
                while ($i -lt $n -and $text[$i] -ne "'") { $i++ }
                $i++
                continue
            }
        }
        if ($c -eq '{' -or $c -eq '(' -or $c -eq '[') {
            $stack.Push($c)
        }
        elseif ($c -eq '}' -or $c -eq ')' -or $c -eq ']') {
            if ($stack.Count -eq 0) { return "第 $($i) 个字符处出现多余的 $c" }
            $open = $stack.Pop()
            $matched = ($open -eq '{' -and $c -eq '}') -or ($open -eq '(' -and $c -eq ')') -or ($open -eq '[' -and $c -eq ']')
            if (-not $matched) { return "第 $($i) 个字符处 $open 与 $c 不匹配" }
        }
        $i++
    }
    if ($stack.Count -gt 0) { return "文件结尾仍有未闭合的 $($stack.Peek())" }
    return $null
}

# 1 必需文件
$required = @(
    'Cargo.toml', 'rust-toolchain.toml', 'README.md', 'README.en.md',
    'CHANGELOG.md', 'CONTRIBUTING.md', 'LICENSE', 'SECURITY.md',
    'docs/PRD.md', 'docs/架构设计.md', 'docs/CLI规范.md', 'docs/UI-UX规范.md',
    'docs/测试计划.md', 'docs/构建与发布.md', 'docs/路线图.md', 'docs/项目规范.md',
    'docs/用户手册.md', 'docs/tasks.md', 'docs/tasks-done.md',
    'crates/memorykit-core/Cargo.toml', 'crates/memorykit-cli/Cargo.toml',
    'crates/memorykit-app/Cargo.toml',
    '.github/workflows/ci.yml', '.github/workflows/release.yml'
)
foreach ($file in $required) {
    if (-not (Test-Path -LiteralPath $file)) { Fail "缺少文件：$file" }
}
# Cargo.lock 必须入库，但只能由 cargo 生成，本机没有工具链时降级为警告。
if (-not (Test-Path -LiteralPath 'Cargo.lock')) {
    Warn '缺少 Cargo.lock：需在任何一台装有 Rust 的机器上执行 cargo generate-lockfile 后提交'
}

# 2 编码与行尾
$textExtensions = @('.rs', '.toml', '.md', '.yml', '.json')
$textFiles = Get-ChildItem -Recurse -File | Where-Object {
    $_.FullName -notmatch '\\target\\' -and ($textExtensions -contains $_.Extension)
}
foreach ($file in $textFiles) {
    $bytes = [System.IO.File]::ReadAllBytes($file.FullName)
    if ($bytes.Length -ge 3 -and $bytes[0] -eq 0xEF -and $bytes[1] -eq 0xBB -and $bytes[2] -eq 0xBF) {
        Fail "存在 UTF-8 BOM：$($file.Name)"
    }
    $text = [System.Text.Encoding]::UTF8.GetString($bytes)
    if ($text.Contains("`r`n")) { Fail "存在 CRLF 行尾：$($file.Name)" }
}

# 3 workspace 成员与版本源
$workspaceToml = Get-TextFile 'Cargo.toml'
foreach ($match in [regex]::Matches($workspaceToml, '"crates/[^"]+"')) {
    $member = $match.Value.Trim('"')
    if (-not (Test-Path -LiteralPath $member)) { Fail "workspace 成员不存在：$member" }
}
foreach ($crate in (Get-ChildItem 'crates' -Directory)) {
    $manifest = Join-Path $crate.FullName 'Cargo.toml'
    if (-not (Test-Path -LiteralPath $manifest)) { continue }
    if ((Get-TextFile $manifest) -match '(?m)^version\s*=') {
        Fail "子 crate 重复声明版本号（应使用 version.workspace = true）：$($crate.Name)"
    }
}

# 4 mod 声明对应文件
$rustFiles = Get-ChildItem -Recurse -File -Filter *.rs
foreach ($file in $rustFiles) {
    $text = Get-TextFile $file.FullName
    foreach ($match in [regex]::Matches($text, '(?m)^\s*(?:pub(?:\(crate\))? )?mod ([a-z0-9_]+);')) {
        $name = $match.Groups[1].Value
        $flat = Join-Path $file.DirectoryName "$name.rs"
        $nested = Join-Path $file.DirectoryName "$name\mod.rs"
        # Rust 允许 module.rs + module/ 子模块并存（如 rules.rs + rules/tests.rs）。
        # 当声明来自 xxx.rs 时，还需检查 xxx/<name>.rs 与 xxx/<name>/mod.rs。
        $sibling = $null
        if ($file.Name -ne 'mod.rs' -and $file.BaseName -ne 'lib' -and $file.BaseName -ne 'main') {
            $dir = Join-Path $file.DirectoryName $file.BaseName
            $sibling = @((Join-Path $dir "$name.rs"), (Join-Path $dir "$name\mod.rs"))
        }
        $found = (Test-Path -LiteralPath $flat) -or (Test-Path -LiteralPath $nested)
        if (-not $found -and $sibling) {
            foreach ($candidate in $sibling) {
                if (Test-Path -LiteralPath $candidate) { $found = $true; break }
            }
        }
        if (-not $found) {
            Fail "$($file.Name) 声明的 mod $name 找不到对应文件"
        }
    }
}

# 5 网络红线
$networkPattern = '\b(reqwest|hyper|ureq|isahc|surf|curl|TcpStream|UdpSocket)\b'
foreach ($file in $rustFiles) {
    if ((Get-TextFile $file.FullName) -match $networkPattern) {
        Fail "出现网络调用痕迹（违反 NFR-09）：$($file.Name)"
    }
}

# 6 行数硬上限
foreach ($file in $rustFiles) {
    $lines = (Get-TextFile $file.FullName).Split("`n").Count
    if ($lines -gt 250) { Fail "文件超过 250 行硬上限（$lines 行）：$($file.FullName.Substring($root.Length + 1))" }
}

# 7 i18n 三语齐全
$textsPath = 'crates/memorykit-core/src/i18n/texts.rs'
if (Test-Path -LiteralPath $textsPath) {
    $texts = Get-TextFile $textsPath
    # 允许一条文案写成多行，先把空白折叠再匹配。
    $collapsed = [regex]::Replace($texts, '\s+', ' ')
    $rowPattern = '([A-Za-z][A-Za-z0-9]*) => \("([^"]*)", "([^"]*)", "([^"]*)"\)'
    $rows = [regex]::Matches($collapsed, $rowPattern)
    $totalRows = [regex]::Matches($collapsed, '=> \("').Count
    if ($rows.Count -ne $totalRows) {
        Fail "i18n 有 $($totalRows - $rows.Count) 行文案不是三语齐全（或用了非直角引号）"
    }
    foreach ($row in $rows) {
        for ($i = 2; $i -le 4; $i++) {
            if ([string]::IsNullOrWhiteSpace($row.Groups[$i].Value)) {
                Fail "i18n 有空白文案：$($row.Groups[1].Value)"
            }
        }
    }
    if ($rows.Count -lt 40) { Fail "i18n 文案行数异常（$($rows.Count)），疑似表格被破坏" }
}

# 8 图标包数量一致
$configRs = 'crates/memorykit-core/src/config/mod.rs'
$iconRs = 'crates/memorykit-app/src/icon.rs'
if ((Test-Path $configRs) -and (Test-Path $iconRs)) {
    $declared = [regex]::Match((Get-TextFile $configRs), 'ICON_PACK_COUNT:\s*u8\s*=\s*(\d+)').Groups[1].Value
    $palettes = [regex]::Matches((Get-TextFile $iconRs), '(?m)^\s{4}\[').Count
    if ($declared -and ([int]$declared -ne $palettes)) {
        Fail "ICON_PACK_COUNT=$declared 与 icon.rs 配色表行数 $palettes 不一致"
    }
}

# 9 Markdown 相对链接
$markdownFiles = @(Get-ChildItem -File -Filter *.md) + @(Get-ChildItem 'docs' -File -Filter *.md)
foreach ($file in $markdownFiles) {
    $text = Get-TextFile $file.FullName
    foreach ($match in [regex]::Matches($text, '\]\(([^)\s]+)\)')) {
        $target = $match.Groups[1].Value
        if ($target -match '^(https?:|mailto:|#)') { continue }
        $target = ($target -split '#')[0]
        if ([string]::IsNullOrWhiteSpace($target)) { continue }
        $candidates = @(
            (Join-Path $file.DirectoryName $target),
            (Join-Path $root $target)
        )
        if (-not ($candidates | Where-Object { Test-Path -LiteralPath $_ })) {
            Fail "$($file.Name) 中的链接无法解析：$target"
        }
    }
}

# 10 文档中反引号内的源码路径引用（Markdown 链接检查的盲区）
$sourceExt = @('.rs', '.toml', '.ps1', '.yml', '.md')
foreach ($file in $markdownFiles) {
    $text = Get-TextFile $file.FullName
    foreach ($match in [regex]::Matches($text, '`((?:crates|scripts|docs|\.github)/[^`]+)`')) {
        $target = $match.Groups[1].Value.Trim()
        # 跳过占位符、通配与目录片段（无扩展名）
        if ($target -match '[\*\?]') { continue }
        if (-not ($sourceExt -contains [System.IO.Path]::GetExtension($target))) { continue }
        if (-not (Test-Path -LiteralPath (Join-Path $root $target))) {
            Fail "$($file.Name) 中引用的源码路径不存在：$target"
        }
    }
}

# 11 tasks.md 状态词
$tasksPath = 'docs/tasks.md'
if (Test-Path $tasksPath) {
    $rows = [regex]::Matches((Get-TextFile $tasksPath), '(?m)^\|\s*(MK-\d+)\s*\|.*\|\s*([a-z]+)\s*\|')
    if ($rows.Count -eq 0) { Warn 'tasks.md 未解析到任何任务行' }
    foreach ($row in $rows) {
        if ($row.Groups[2].Value -notin @('todo', 'doing', 'done', 'blocked')) {
            Fail "tasks.md 中 $($row.Groups[1].Value) 状态词非法：$($row.Groups[2].Value)"
        }
    }
}

# 12 括号平衡
foreach ($file in $rustFiles) {
    $problem = Test-BracketBalance (Get-TextFile $file.FullName)
    if ($problem) { Fail "$($file.FullName.Substring($root.Length + 1)) 括号不平衡：$problem" }
}

# 汇总
Write-Host ""
Write-Host "MemoryKit 本地轻量门禁" -ForegroundColor Cyan
Write-Host "  检查文件：$($textFiles.Count) 个文本、$($rustFiles.Count) 个 Rust 源文件"
foreach ($warning in $warnings) { Write-Host "  [WARN] $warning" -ForegroundColor Yellow }
foreach ($failure in $failures) { Write-Host "  [FAIL] $failure" -ForegroundColor Red }
if ($failures.Count -eq 0) {
    Write-Host "  结果：通过（$($warnings.Count) 条警告）" -ForegroundColor Green
    exit 0
}
Write-Host "  结果：失败（$($failures.Count) 项）" -ForegroundColor Red
exit 1
