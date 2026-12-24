'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { executable } = require('./bin/devdef.cjs');
const { validate } = require('../scripts/validate-package.cjs');
const platforms = require('./platforms.json');
function fixture(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'devdef-npm-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  return root;
}
test('resolves every supported platform and rejects unsupported/missing binaries', t => {
  const root = fixture(t);
  assert.throws(() => executable(root, 'freebsd', 'x64'), /Unsupported platform/);
  assert.throws(() => executable(root, 'linux', 'x64'), /binary missing/);
  for (const [key, value] of Object.entries(platforms)) {
    const binary = path.join(root, 'native', key, value.file);
    fs.mkdirSync(path.dirname(binary), { recursive: true });
    fs.writeFileSync(binary, 'fixture', { mode: 0o755 });
    const [platform, arch] = key.split('-');
    assert.equal(executable(root, platform, arch), binary);
  }
});
test('release validation refuses missing targets and inconsistent versions', t => {
  const root = fixture(t);
  fs.writeFileSync(path.join(root, 'package.json'), JSON.stringify({ version: '0.2.0', license: 'MIT' }));
  fs.writeFileSync(path.join(root, 'Cargo.toml'), 'version = "0.2.0"\nlicense = "MIT"\n');
  fs.writeFileSync(path.join(root, 'Cargo.lock'), '[[package]]\nname = "devdef"\nversion = "0.2.0"\n');
  fs.mkdirSync(path.join(root, 'npm/bin'), { recursive: true });
  fs.writeFileSync(path.join(root, 'npm/bin/devdef.cjs'), '#!/usr/bin/env node\n');
  for (const file of ['npm/platforms.json', 'README.md', 'readme-zh.md', 'LICENSE']) fs.writeFileSync(path.join(root, file), 'fixture');
  for (const [key, value] of Object.entries(platforms)) {
    assert.throws(() => validate(root), /Missing native/);
    const binary = path.join(root, 'native', key, value.file);
    fs.mkdirSync(path.dirname(binary), { recursive: true });
    fs.writeFileSync(binary, 'fixture', { mode: 0o755 });
  }
  if (process.platform === 'win32') assert.throws(() => validate(root), /Pack the complete release on Linux or macOS/);
  else validate(root);
  validate(root, 'win32-x64');
  fs.writeFileSync(path.join(root, 'Cargo.lock'), '[[package]]\nname = "devdef"\nversion = "0.1.0"\n');
  assert.throws(() => validate(root), /Cargo.lock and npm versions must match/);
  fs.writeFileSync(path.join(root, 'Cargo.lock'), '[[package]]\nname = "devdef"\nversion = "0.2.0"\n');
  fs.writeFileSync(path.join(root, 'npm/bin/devdef.cjs'), '#!/usr/bin/env node\r\n');
  assert.throws(() => validate(root), /shebang/);
  fs.writeFileSync(path.join(root, 'npm/bin/devdef.cjs'), '#!/usr/bin/env node\n');
  fs.unlinkSync(path.join(root, 'readme-zh.md'));
  assert.throws(() => validate(root), /Missing package file: readme-zh.md/);
  fs.writeFileSync(path.join(root, 'readme-zh.md'), 'fixture');
  fs.unlinkSync(path.join(root, 'LICENSE'));
  assert.throws(() => validate(root), /Missing package file: LICENSE/);
  fs.writeFileSync(path.join(root, 'LICENSE'), 'fixture');
  fs.writeFileSync(path.join(root, 'package.json'), JSON.stringify({ version: '0.2.0', license: 'UNLICENSED' }));
  assert.throws(() => validate(root), /licenses must both be MIT/);
  fs.writeFileSync(path.join(root, 'package.json'), JSON.stringify({ version: '0.2.0', license: 'MIT' }));
  fs.writeFileSync(path.join(root, 'Cargo.toml'), 'version = "0.2.0"\nlicense = "UNLICENSED"\n');
  assert.throws(() => validate(root), /licenses must both be MIT/);
  fs.writeFileSync(path.join(root, 'Cargo.toml'), 'version = "0.1.0"\n');
  assert.throws(() => validate(root), /versions must match/);
});
test('launcher forwards argument boundaries, working directory, exit code and stdio', t => {
  if (process.platform === 'win32') return t.skip('POSIX fixture; Windows native launcher is exercised by package smoke test');
  const root = fixture(t);
  fs.cpSync(path.join(__dirname, 'bin'), path.join(root, 'npm/bin'), { recursive: true });
  fs.copyFileSync(path.join(__dirname, 'platforms.json'), path.join(root, 'npm/platforms.json'));
  const file = path.join(root, 'native', `${process.platform}-${process.arch}`, 'devdef');
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, '#!/bin/sh\nprintf "%s\\n" "$1" "$PWD"\nexit 7\n', { mode: 0o755 });
  const result = spawnSync(process.execPath, [path.join(root, 'npm/bin/devdef.cjs'), 'argument with spaces'], { cwd: root, encoding: 'utf8' });
  assert.equal(result.status, 7);
  assert.equal(result.stdout, `argument with spaces\n${root}\n`);
});
