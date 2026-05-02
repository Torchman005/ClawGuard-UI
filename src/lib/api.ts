import { invoke } from '@tauri-apps/api/core';
import type { SystemStatus, Alert, WhitelistEntry, LogEntry } from './types';

export async function getSystemStatus(): Promise<SystemStatus> {
    return invoke<SystemStatus>('get_system_status');
}

export async function getAlerts(): Promise<Alert[]> {
    return invoke<Alert[]>('get_alerts');
}

export async function getWhitelist(): Promise<WhitelistEntry[]> {
    return invoke<WhitelistEntry[]>('get_whitelist');
}

export async function addWhitelist(path: string, hash?: string): Promise<string> {
    return invoke<string>('add_whitelist', { path, hash });
}

export async function removeWhitelist(path: string): Promise<string> {
    return invoke<string>('remove_whitelist', { path });
}

export async function toggleGuard(): Promise<boolean> {
    return invoke<boolean>('toggle_guard');
}

export async function getLogs(): Promise<LogEntry[]> {
    return invoke<LogEntry[]>('get_logs');
}

export async function clearLogs(): Promise<void> {
    return invoke<void>('clear_logs');
}
