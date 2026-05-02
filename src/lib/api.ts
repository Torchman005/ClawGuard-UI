import { commands } from './bindings';
import type { SystemStatus, Alert, WhitelistEntry, LogEntry, SuccessResponse } from './bindings';

export async function getSystemStatus(): Promise<SystemStatus> {
    return commands.getSystemStatus();
}

export async function getAlerts(): Promise<Alert[]> {
    return commands.getAlerts();
}

export async function getWhitelist(): Promise<WhitelistEntry[]> {
    return commands.getWhitelist();
}

export async function addWhitelist(path: string, hash?: string): Promise<string> {
    const res = await commands.addWhitelist(path, hash || null);
    return res.success ? "Success" : "Failed";
}

export async function removeWhitelist(path: string): Promise<string> {
    const res = await commands.removeWhitelist(path);
    return res.success ? "Success" : "Failed";
}

export async function toggleGuard(): Promise<boolean> {
    return commands.toggleGuard();
}

export async function getLogs(): Promise<LogEntry[]> {
    return commands.getLogs();
}

export async function clearLogs(): Promise<void> {
    await commands.clearLogs();
}
