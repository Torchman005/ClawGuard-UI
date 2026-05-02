<script lang="ts">
    import { onMount, onDestroy } from 'svelte';
    import { getSystemStatus, toggleGuard } from '$lib/api';
    import type { SystemStatus } from '$lib/bindings';
    import { unreadAlertsCount } from '$lib/stores/alerts';

    let status = $state<SystemStatus | null>(null);
    let interval: ReturnType<typeof setInterval>;
    
    // We add unread alerts to the base alerts count for dynamic updates
    let totalAlerts = $derived((status?.alerts_count || 0) + $unreadAlertsCount);

    async function loadStatus() {
        try {
            status = await getSystemStatus();
        } catch (e) {
            console.error('Failed to load status:', e);
        }
    }

    async function handleToggle() {
        try {
            await toggleGuard();
            await loadStatus();
        } catch (e) {
            console.error('Failed to toggle guard:', e);
        }
    }

    onMount(() => {
        loadStatus();
        interval = setInterval(loadStatus, 2000);
    });

    onDestroy(() => {
        if (interval) clearInterval(interval);
    });
</script>

<div class="p-8 h-full overflow-y-auto">
    <h2 class="text-2xl font-bold mb-6 text-gray-100">Dashboard</h2>

    {#if status}
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
            <!-- Status Card -->
            <div class="bg-[#2a2a3c] rounded-xl p-6 border border-gray-700 flex flex-col justify-between">
                <div>
                    <h3 class="text-gray-400 text-sm font-medium mb-1">Protection Status</h3>
                    <div class="flex items-center space-x-2">
                        <div class="w-3 h-3 rounded-full {status.guard_active ? 'bg-success' : 'bg-danger'} shadow-[0_0_8px_currentColor]"></div>
                        <span class="text-xl font-bold {status.guard_active ? 'text-success' : 'text-danger'}">
                            {status.guard_active ? 'Active' : 'Stopped'}
                        </span>
                    </div>
                </div>
                <button
                    class="mt-4 w-full py-2 rounded-lg font-medium transition-colors {status.guard_active ? 'bg-danger/20 text-danger hover:bg-danger/30' : 'bg-success/20 text-success hover:bg-success/30'}"
                    onclick={handleToggle}
                >
                    {status.guard_active ? 'Stop Protection' : 'Start Protection'}
                </button>
            </div>

            <!-- Alerts Card -->
            <div class="bg-[#2a2a3c] rounded-xl p-6 border border-gray-700 relative">
                {#if $unreadAlertsCount > 0}
                    <div class="absolute top-4 right-4 bg-danger text-dark-bg text-xs font-bold px-2 py-1 rounded-full animate-pulse">
                        +{$unreadAlertsCount} New
                    </div>
                {/if}
                <h3 class="text-gray-400 text-sm font-medium mb-1">Today's Alerts</h3>
                <p class="text-3xl font-bold text-warning">{totalAlerts}</p>
            </div>

            <!-- File Changes Card -->
            <div class="bg-[#2a2a3c] rounded-xl p-6 border border-gray-700">
                <h3 class="text-gray-400 text-sm font-medium mb-1">File Changes</h3>
                <p class="text-3xl font-bold text-primary">{status.total_file_changes}</p>
            </div>

            <!-- Network Blocks Card -->
            <div class="bg-[#2a2a3c] rounded-xl p-6 border border-gray-700">
                <h3 class="text-gray-400 text-sm font-medium mb-1">Network Blocks</h3>
                <p class="text-3xl font-bold text-gray-100">{status.network_blocks}</p>
            </div>
        </div>

        <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
            <!-- CPU Usage -->
            <div class="bg-[#2a2a3c] rounded-xl p-6 border border-gray-700 flex flex-col items-center">
                <h3 class="text-gray-400 text-sm font-medium mb-4 w-full">CPU Usage</h3>
                <div class="relative w-40 h-40">
                    <svg class="w-full h-full transform -rotate-90" viewBox="0 0 100 100">
                        <circle cx="50" cy="50" r="40" stroke="currentColor" stroke-width="10" fill="transparent" class="text-gray-700" />
                        <circle cx="50" cy="50" r="40" stroke="currentColor" stroke-width="10" fill="transparent"
                            stroke-dasharray="251.2"
                            stroke-dashoffset={251.2 - (251.2 * status.cpu_usage) / 100}
                            class="text-primary transition-all duration-500 ease-out" />
                    </svg>
                    <div class="absolute inset-0 flex items-center justify-center">
                        <span class="text-2xl font-bold">{status.cpu_usage.toFixed(1)}%</span>
                    </div>
                </div>
            </div>

            <!-- Memory Usage -->
            <div class="bg-[#2a2a3c] rounded-xl p-6 border border-gray-700 flex flex-col items-center">
                <h3 class="text-gray-400 text-sm font-medium mb-4 w-full">Memory Usage</h3>
                <div class="relative w-40 h-40">
                    <svg class="w-full h-full transform -rotate-90" viewBox="0 0 100 100">
                        <circle cx="50" cy="50" r="40" stroke="currentColor" stroke-width="10" fill="transparent" class="text-gray-700" />
                        <circle cx="50" cy="50" r="40" stroke="currentColor" stroke-width="10" fill="transparent"
                            stroke-dasharray="251.2"
                            stroke-dashoffset={251.2 - (251.2 * (status.memory_mb / 8192)) /* Assume 8GB max for demo */}
                            class="text-warning transition-all duration-500 ease-out" />
                    </svg>
                    <div class="absolute inset-0 flex items-center justify-center flex-col">
                        <span class="text-xl font-bold">{status.memory_mb}</span>
                        <span class="text-xs text-gray-400">MB</span>
                    </div>
                </div>
            </div>
        </div>
    {:else}
        <div class="flex items-center justify-center h-64">
            <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-primary"></div>
        </div>
    {/if}
</div>
