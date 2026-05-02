export interface SystemStatus {
    guard_active: boolean;
    alerts_count: number;
    cpu_usage: number;
    memory_mb: number;
    total_file_changes: number;
    network_blocks: number;
}

export interface Alert {
    id: string;
    level: string;
    message: string;
    timestamp: string;
}

export interface WhitelistEntry {
    path: string;
    hash?: string;
    added_at: string;
}

export interface LogEntry {
    level: string;
    timestamp: string;
    message: string;
    source: string;
}
