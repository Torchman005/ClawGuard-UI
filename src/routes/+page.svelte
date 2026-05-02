<script lang="ts">
    import Sidebar from '$lib/components/Sidebar.svelte';
    import Dashboard from '$lib/components/Dashboard.svelte';
    import Rules from '$lib/components/Rules.svelte';
    import Logs from '$lib/components/Logs.svelte';

    let currentTab = $state('dashboard');
</script>

<Sidebar {currentTab} onTabSelect={(t) => currentTab = t} />

<main class="flex-1 bg-[#1e1e2e] h-full overflow-hidden">
    {#if currentTab === 'dashboard'}
        <Dashboard />
    {:else if currentTab === 'rules'}
        <Rules />
    {:else if currentTab === 'logs'}
        <Logs />
    {/if}
</main>
