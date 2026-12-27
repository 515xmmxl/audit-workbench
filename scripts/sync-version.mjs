// 发布流水线使用：将 VERSION 同步到 package.json、tauri.conf.json、Cargo.toml
import fs from "node:fs";

const version = process.env.VERSION;
if (!version || !/^\d+\.\d+\.\d+$/.test(version)) {
  console.error(`版本号不正确：${version}`);
  process.exit(1);
}

function replaceVersion(file, pattern) {
  const text = fs.readFileSync(file, "utf8");
  if (!pattern.test(text)) {
    console.error(`未在 ${file} 中找到需要替换的版本号`);
    process.exit(1);
  }
  fs.writeFileSync(file, text.replace(pattern, `"version": "${version}"`));
}

// Cargo.toml 用 TOML 语法，单独处理
function replaceCargoVersion(file) {
  const text = fs.readFileSync(file, "utf8");
  if (!/^version = "[^"]+"/m.test(text)) {
    console.error(`未在 ${file} 中找到 [package] version`);
    process.exit(1);
  }
  fs.writeFileSync(file, text.replace(/^version = "[^"]+"/m, `version = "${version}"`));
}

replaceVersion("package.json", /"version":\s*"[^"]+"/);
replaceVersion("src-tauri/tauri.conf.json", /"version":\s*"[^"]+"/);
replaceCargoVersion("src-tauri/Cargo.toml");
console.log(`版本号已同步为 ${version}`);
