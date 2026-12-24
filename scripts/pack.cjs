'use strict';
const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { validate } = require('./validate-package.cjs');
const platforms = require('../npm/platforms.json');
const root = path.resolve(__dirname, '..');
const local = process.argv.includes('--local');
const key = `${process.platform}-${process.arch}`;
try {
  const pkg = JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8').replace(/^\uFEFF/, ''));
  if (local) {
    const entry = platforms[key];
    if (!entry) throw new Error(`Unsupported platform: ${key}`);
    const source = path.join(root, 'target', 'release', entry.file);
    const result = spawnSync(source, ['--version'], { encoding: 'utf8' });
    if (result.status !== 0 || result.stdout.trim() !== `devdef ${pkg.version}`) throw new Error('Build a matching native release first: cargo build --release --locked');
    fs.mkdirSync(path.join(root, 'native', key), { recursive: true });
    fs.copyFileSync(source, path.join(root, 'native', key, entry.file));
  }
  const keys = local ? [key] : Object.keys(platforms);
  for (const platform of keys) {
    const file = path.join(root, 'native', platform, platforms[platform].file);
    if (fs.existsSync(file) && fs.lstatSync(file).isFile()) fs.chmodSync(file, 0o755);
  }
  validate(root, local ? key : undefined);
  const stage = fs.mkdtempSync(path.join(root, '.npm-stage-'));
  for (const platform of keys) {
    const file = platforms[platform].file;
    const dest = path.join(stage, 'native', platform, file);
    fs.mkdirSync(path.dirname(dest), { recursive: true });
    fs.copyFileSync(path.join(root, 'native', platform, file), dest);
    fs.chmodSync(dest, 0o755);
  }
  fs.cpSync(path.join(root, 'npm'), path.join(stage, 'npm'), { recursive: true, filter: source => !source.endsWith('.test.cjs') });
  fs.chmodSync(path.join(stage, 'npm/bin/devdef.cjs'), 0o755);
  for (const file of ['README.md', 'readme-zh.md', 'LICENSE']) fs.copyFileSync(path.join(root, file), path.join(stage, file));
  delete pkg.scripts;
  if (local) {
    pkg.private = true;
    pkg.os = [process.platform]; pkg.cpu = [process.arch];
    pkg.description += ` (local ${key} preview; not for publication)`;
  }
  fs.writeFileSync(path.join(stage, 'package.json'), JSON.stringify(pkg, null, 2) + '\n');
  const out = path.join(root, 'dist', local ? `local-${key}` : 'release');
  fs.mkdirSync(out, { recursive: true });
  const npm = process.env.npm_execpath;
  if (!npm) throw new Error('Run this script through npm run pack:local or npm run pack:release');
  const result = spawnSync(process.execPath, [npm, 'pack', '--ignore-scripts', '--pack-destination', out], { cwd: stage, stdio: 'inherit' });
  if (result.status !== 0) throw new Error('npm pack failed');
  console.log(`Package saved to ${out}`);
} catch (error) { console.error(error.message); process.exitCode = 1; }
