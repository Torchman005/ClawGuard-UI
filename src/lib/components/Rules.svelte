<script lang="ts">
    import { onMount } from 'svelte';
    import { getWhitelist, addWhitelist, removeWhitelist } from '$lib/api';
    import type { WhitelistEntry } from '$lib/bindings';

    let rules = $state<WhitelistEntry[]>([]);
    let newPath = $state('');
    let newHash = $state('');
    let loading = $state(true);

    async function loadRules() {
        loading = true;
        try {
            rules = await getWhitelist();
        } catch (e) {
            console.error('Failed to load whitelist:', e);
        } finally {
            loading = false;
        }
    }

    async function handleAdd(e: Event) {
        e.preventDefault();
        if (!newPath) return;
        
        try {
            await addWhitelist(newPath, newHash || undefined);
            newPath = '';
            newHash = '';
            await loadRules();
        } catch (e) {
            console.error('Failed to add rule:', e);
        }
    }

    async function handleRemove(path: string) {
        try {
            await removeWhitelist(path);
            await loadRules();
        } catch (e) {
            console.error('Failed to remove rule:', e);
        }
    }

    onMount(() => {
        loadRules();
    });
</script>

<div class="p-8 h-full flex flex-col">
    <h2 class="text-2xl font-bold mb-6 text-gray-100">Rules Management</h2>

    <div class="bg-[#2a2a3c] rounded-xl p-6 border border-gray-700 mb-6">
        <h3 class="text-lg font-medium mb-4">Add Whitelist Rule</h3>
        <form onsubmit={handleAdd} class="flex items-end space-x-4">
            <div class="flex-1">
                <label for="path" class="block text-sm font-medium text-gray-400 mb-1">Process / File Path *</label>
                <input 
                    id="path"
                    type="text" 
                    bind:value={newPath} 
                    placeholder="C:\Program Files\App\app.exe"
                    class="w-full bg-[#1e1e2e] border border-gray-600 rounded-lg px-4 py-2 text-gray-200 focus:outline-none focus:border-primary"
                    required
                />
            </div>
            <div class="flex-1">
                <label for="hash" class="block text-sm font-medium text-gray-400 mb-1">Hash (Optional)</label>
                <input 
                    id="hash"
                    type="text" 
                    bind:value={newHash} 
                    placeholder="SHA256 Hash..."
                    class="w-full bg-[#1e1e2e] border border-gray-600 rounded-lg px-4 py-2 text-gray-200 focus:outline-none focus:border-primary"
                />
            </div>
            <button 
                type="submit"
                class="bg-primary text-[#1e1e2e] font-semibold px-6 py-2 rounded-lg hover:bg-opacity-90 transition-colors h-[42px]"
            >
                Add Rule
            </button>
        </form>
    </div>

    <div class="bg-[#2a2a3c] rounded-xl border border-gray-700 flex-1 overflow-hidden flex flex-col">
        <div class="overflow-x-auto">
            <table class="w-full text-left text-sm">
                <thead class="bg-gray-800 text-gray-400">
                    <tr>
                        <th class="px-6 py-3 font-medium">Path</th>
                        <th class="px-6 py-3 font-medium">Hash</th>
                        <th class="px-6 py-3 font-medium">Added At</th>
                        <th class="px-6 py-3 font-medium text-right">Actions</th>
                    </tr>
                </thead>
                <tbody class="divide-y divide-gray-700">
                    {#if loading}
                        <tr>
                            <td colspan="4" class="px-6 py-8 text-center text-gray-400">Loading...</td>
                        </tr>
                    {:else if rules.length === 0}
                        <tr>
                            <td colspan="4" class="px-6 py-8 text-center text-gray-400">No whitelist rules found.</td>
                        </tr>
                    {:else}
                        {#each rules as rule}
                            <tr class="hover:bg-gray-800/50 transition-colors">
                                <td class="px-6 py-4 font-mono text-gray-300">{rule.path}</td>
                                <td class="px-6 py-4 font-mono text-gray-400 text-xs">{rule.hash || '-'}</td>
                                <td class="px-6 py-4 text-gray-400">{new Date(rule.added_at).toLocaleString()}</td>
                                <td class="px-6 py-4 text-right">
                                    <button 
                                        onclick={() => handleRemove(rule.path)}
                                        class="text-danger hover:text-danger/80 transition-colors p-1"
                                        title="Remove"
                                    >
                                        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                                        </svg>
                                    </button>
                                </td>
                            </tr>
                        {/each}
                    {/if}
                </tbody>
            </table>
        </div>
    </div>
</div>
