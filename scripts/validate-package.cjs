'use strict';
const fs = require('node:fs');
const path = require('node:path');
const platforms = require('../npm/platforms.json');
function validate(root, localKey) {
  const pkg = JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8').replace(/^\uFEFF/, ''));
  const cargo = fs.readFileSync(path.join(root, 'Cargo.toml'), 'utf8');
  const version = cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
  if (version !== pkg.version) throw new Error('Cargo and npm versions must match');
  if (pkg.license !== 'MIT' || cargo.match(/^license\s*=\s*"([^"]+)"/m)?.[1] !== 'MIT') throw new Error('Cargo and npm licenses must both be MIT');
  const lock = fs.readFileSync(path.join(root, 'Cargo.lock'), 'utf8');
  if (lock.match(/\[\[package\]\]\s+name = "devdef"\s+version = "([^"]+)"/)?.[1] !== pkg.version) throw new Error('Cargo.lock and npm versions must match');
  for (const file of ['npm/bin/devdef.cjs', 'npm/platforms.json', 'README.md', 'readme-zh.md', 'LICENSE']) {
    const target = path.join(root, file);
    if (!fs.existsSync(target) || !fs.lstatSync(target).isFile() || fs.statSync(target).size === 0) throw new Error(`Missing package file: ${file}`);
  }
  if (!fs.readFileSync(path.join(root, 'npm/bin/devdef.cjs'), 'utf8').startsWith('#!/usr/bin/env node\n')) throw new Error('Launcher must start with a Node shebang using LF line endings');
  if (localKey && !platforms[localKey]) throw new Error(`Unsupported platform: ${localKey}`);
  for (const key of localKey ? [localKey] : Object.keys(platforms)) {
    const binary = path.join(root, 'native', key, platforms[key].file);
    if (!fs.existsSync(binary) || !fs.lstatSync(binary).isFile() || fs.statSync(binary).size === 0) throw new Error(`Missing native executable: ${key}. Run the native package build workflow before packing a release.`);
    if (process.platform !== 'win32' && !key.startsWith('win32-') && !(fs.statSync(binary).mode & 0o111)) throw new Error(`Native executable is not executable: ${key}. Use npm run pack:release to prepare executable permissions.`);
  }
  if (!localKey && process.platform === 'win32') throw new Error('Pack the complete release on Linux or macOS to preserve Unix executable permissions. Use the Build npm package workflow.');
}
if (require.main === module) {
  try { validate(path.resolve(__dirname, '..')); }
  catch (error) { console.error(error.message); process.exitCode = 1; }
}
module.exports = { validate };
