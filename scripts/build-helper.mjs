// Builds the elevated helper sidecar and copies it to src-tauri/binaries
// using the file names Tauri expects for external binaries.
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const debug = process.argv.includes('--debug');
const profile = debug ? 'debug' : 'release';
const cargoArgs = ['build', '-p', 'swiftclean-helper'];
if (!debug) cargoArgs.push('--release');

console.log(`[build:helper] cargo ${cargoArgs.join(' ')}`);
execFileSync('cargo', cargoArgs, { cwd: root, stdio: 'inherit' });

const src = join(root, 'target', profile, 'swiftclean-helper.exe');
if (!existsSync(src)) {
  console.error(`[build:helper] Helper binary not found at ${src}`);
  process.exit(1);
}

const binDir = join(root, 'src-tauri', 'binaries');
mkdirSync(binDir, { recursive: true });
const triple = process.env.TAURI_ENV_TARGET_TRIPLE || process.env.TARGET_TRIPLE || 'x86_64-pc-windows-msvc';
const names = [`swiftclean-helper-${triple}.exe`, 'swiftclean-helper.exe'];
for (const name of names) {
  const dest = join(binDir, name);
  copyFileSync(src, dest);
  console.log(`[build:helper] ${dest} (${statSync(dest).size} bytes)`);
}
