<script lang="ts">
    import { onMount, onDestroy } from 'svelte';
    import { getLogs, clearLogs } from '$lib/api';
    import type { LogEntry } from '$lib/bindings';
    import { liveAlerts, clearLiveAlerts } from '$lib/stores/alerts';

    let logs = $state<(LogEntry & { isNew?: boolean })[]>([]);
    let filterLevel = $state<string>('All');
    let interval: ReturnType<typeof setInterval>;

    // Combine initial logs with live alerts mapped to LogEntry format
    let allLogs = $derived([
        ...$liveAlerts.map(alert => ({
            level: alert.level,
            timestamp: alert.timestamp,
            message: alert.message,
            source: alert.process_name,
            isNew: true // custom property to highlight new rows
        })),
        ...logs
    ]);

    let filteredLogs = $derived(
        filterLevel === 'All' 
            ? allLogs 
            : allLogs.filter(log => log.level.toLowerCase() === filterLevel.toLowerCase())
    );

    async function loadLogs() {
        try {
            logs = await getLogs();
        } catch (e) {
            console.error('Failed to load logs:', e);
        }
    }

    async function handleClear() {
        try {
            await clearLogs();
            logs = [];
            clearLiveAlerts();
        } catch (e) {
            console.error('Failed to clear logs:', e);
        }
    }

    function getLevelColor(level: string) {
        switch (level.toLowerCase()) {
            case 'info': return 'text-primary bg-primary/10';
            case 'warning': return 'text-warning bg-warning/10';
            case 'error': 
            case 'critical': return 'text-danger bg-danger/10';
            default: return 'text-gray-300 bg-gray-700/50';
        }
    }

    onMount(() => {
        loadLogs();
        interval = setInterval(loadLogs, 5000);
    });

    onDestroy(() => {
        if (interval) clearInterval(interval);
    });
</script>

<div class="p-8 h-full flex flex-col">
    <div class="flex justify-between items-center mb-6">
        <h2 class="text-2xl font-bold text-gray-100">System Logs</h2>
        <div class="flex space-x-4">
            <select 
                bind:value={filterLevel}
                class="bg-[#2a2a3c] border border-gray-600 rounded-lg px-4 py-2 text-gray-200 focus:outline-none focus:border-primary"
            >
                <option value="All">All Levels</option>
                <option value="Info">Info</option>
                <option value="Warning">Warning</option>
                <option value="Error">Error</option>
            </select>
            <button 
                onclick={handleClear}
                class="flex items-center space-x-2 bg-gray-700 hover:bg-gray-600 text-gray-200 px-4 py-2 rounded-lg transition-colors"
            >
                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                </svg>
                <span>Clear</span>
            </button>
        </div>
    </div>

    <div class="bg-[#2a2a3c] rounded-xl border border-gray-700 flex-1 overflow-hidden flex flex-col">
        <div class="overflow-y-auto flex-1 p-2">
            <table class="w-full text-left text-sm">
                <thead class="bg-[#2a2a3c] text-gray-400 sticky top-0 z-10">
                    <tr>
                        <th class="px-6 py-3 font-medium">Time</th>
                        <th class="px-6 py-3 font-medium">Level</th>
                        <th class="px-6 py-3 font-medium">Source</th>
                        <th class="px-6 py-3 font-medium">Message</th>
                    </tr>
                </thead>
                <tbody class="divide-y divide-gray-700">
                    {#if filteredLogs.length === 0}
                        <tr>
                            <td colspan="4" class="px-6 py-8 text-center text-gray-400">No logs found.</td>
                        </tr>
                    {:else}
                        {#each filteredLogs as log}
                            <tr class="transition-colors {log.isNew ? 'bg-danger/5 hover:bg-danger/10' : 'hover:bg-gray-800/50'}">
                                <td class="px-6 py-3 text-gray-400 whitespace-nowrap">
                                    {new Date(log.timestamp).toLocaleTimeString()}
                                    {#if log.isNew}
                                        <span class="ml-2 inline-flex w-2 h-2 rounded-full bg-danger animate-pulse"></span>
                                    {/if}
                                </td>
                                <td class="px-6 py-3 whitespace-nowrap">
                                    <span class="px-2.5 py-1 rounded-full text-xs font-medium {getLevelColor(log.level)}">
                                        {log.level}
                                    </span>
                                </td>
                                <td class="px-6 py-3 font-mono text-gray-300 text-xs truncate max-w-[150px]" title={log.source}>
                                    {log.source}
                                </td>
                                <td class="px-6 py-3 text-gray-200">
                                    {log.message}
                                </td>
                            </tr>
                        {/each}
                    {/if}
                </tbody>
            </table>
        </div>
    </div>
</div>
