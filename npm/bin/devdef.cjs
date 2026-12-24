#!/usr/bin/env node
'use strict';
const path = require('node:path');
const fs = require('node:fs');
const { spawn } = require('node:child_process');
const platforms = require('../platforms.json');

function executable(root, platform = process.platform, arch = process.arch) {
  const key = `${platform}-${arch}`;
  const entry = platforms[key];
  if (!entry) throw new Error(`Unsupported platform: ${key}. Supported: ${Object.keys(platforms).join(', ')}`);
  const binary = path.join(root, 'native', key, entry.file);
  if (!fs.existsSync(binary)) throw new Error(`DevDef binary missing for ${key}. Reinstall the published package with npm install -g devdef@0.2.0, or use a package built for this platform.`);
  return binary;
}
function main() {
  let binary;
  try { binary = executable(path.resolve(__dirname, '../..')); }
  catch (error) { console.error(`DevDef: ${error.message}`); process.exitCode = 1; return; }
  const child = spawn(binary, process.argv.slice(2), { stdio: 'inherit', windowsHide: false });
  // Keep terminal input connected and forward interrupts sent to the wrapper.
  const forward = signal => { if (!child.killed) child.kill(signal); };
  const interrupt = () => forward('SIGINT');
  const terminate = () => forward('SIGTERM');
  process.on('SIGINT', interrupt);
  process.on('SIGTERM', terminate);
  child.on('error', error => {
    console.error(`DevDef: Cannot start native executable: ${error.message}`);
    process.exitCode = 1;
  });
  child.on('close', (code, signal) => {
    process.removeListener('SIGINT', interrupt);
    process.removeListener('SIGTERM', terminate);
    process.exitCode = code ?? (signal === 'SIGINT' ? 130 : signal === 'SIGTERM' ? 143 : 1);
  });
}
if (require.main === module) main();
module.exports = { executable };
