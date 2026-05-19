#!/usr/bin/env node
import { spawnSync } from 'node:child_process';
import process from 'node:process';

const tag = 'desktop-dev-preflight';

const probe = spawnSync('cargo', ['tauri', '--version'], {
  stdio: ['ignore', 'pipe', 'pipe'],
  encoding: 'utf8',
});

if (probe.error || probe.status !== 0) {
  const stderr = (probe.stderr || '').trim();
  const reason = probe.error ? probe.error.message : `exit status ${probe.status}`;
  const message = [
    `${tag}: Tauri CLI not detected (cargo tauri --version: ${reason}).`,
    `${tag}: required host runtime prerequisite per docs/02-design-planning/dec-os-001-windows-linux-desktop-target.md (DEC-OS-001).`,
    `${tag}: install the Tauri 2 CLI (e.g., cargo install tauri-cli --version "^2") and the host WebView runtime (Linux WebKitGTK 4.1 / Windows WebView2) before retrying.`,
    `${tag}: probe stderr: ${stderr}`,
    `${tag}: this script is fail-closed by design; no cargo tauri dev was started.`,
  ].join('\n');
  process.stderr.write(`${message}\n`);
  process.exit(1);
}

const detectedVersion = (probe.stdout || '').trim();
const message = [
  `${tag}: Tauri CLI detected.`,
  `${tag}: cargo tauri --version: ${detectedVersion}`,
  `${tag}: this preflight does not launch the desktop application.`,
  `${tag}: to launch in dev mode, run: cargo tauri dev --manifest-path apps/desktop/Cargo.toml --features tauri-app`,
  `${tag}: per docs/02-design-planning/desktop-entrypoint-dependency-adoption-authorized-decision.md §6, real launch is a user-executed gate.`,
].join('\n');
process.stdout.write(`${message}\n`);
process.exit(0);
