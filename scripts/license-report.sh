#!/usr/bin/env bash
# 生成依赖许可清单（人工核查用，不阻断 CI）。
# 用法：bash scripts/license-report.sh > reports/licenses.txt
#
# 说明：本机无 Rust 工具链时该脚本不可用；CI 的 audit job 会带上完整依赖树。
# 输出格式：<包名> <版本> <许可标识>
set -euo pipefail

if ! command -v cargo > /dev/null 2>&1; then
  echo "需要 cargo（cargo install cargo-about）" >&2
  exit 1
fi

if ! cargo about --version > /dev/null 2>&1; then
  echo "未安装 cargo-about，请先执行：cargo install cargo-about" >&2
  exit 1
fi

cargo about generate --all-features --format=text > /dev/null
cargo about generate --all-features --format=json \
  | node -e '
let s = "";
process.stdin.on("data", (d) => (s += d)).on("end", () => {
  const data = JSON.parse(s);
  const rows = [];
  const walk = (items) => {
    for (const item of items || []) {
      rows.push([item.name, item.version, item.license || "UNKNOWN"].join("\t"));
      walk(item.dependencies);
    }
  };
  walk(data);
  rows.sort();
  console.log("package\tversion\tlicense");
  console.log(rows.join("\n"));
});
'
