<script lang="ts">
    import '../app.css';
    import { onMount, onDestroy } from 'svelte';
    import { listen, type UnlistenFn } from '@tauri-apps/api/event';
    import { getCurrentWindow } from '@tauri-apps/api/window';
    import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification';
    import type { Alert } from '$lib/bindings';
    import { addLiveAlert } from '$lib/stores/alerts';

    let unlisten: UnlistenFn | null = null;

    onMount(async () => {
        // Request notification permission
        let permissionGranted = await isPermissionGranted();
        if (!permissionGranted) {
            const permission = await requestPermission();
            permissionGranted = permission === 'granted';
        }

        // Global listener for new alerts
        unlisten = await listen<Alert>('new-alert', async (event) => {
            const alert = event.payload;
            addLiveAlert(alert);

            const focused = await getCurrentWindow().isFocused();
            if (!focused && permissionGranted) {
                sendNotification({
                    title: `ClawGuard Alert: ${alert.level.toUpperCase()}`,
                    body: alert.message,
                });
            }
        });
    });

    onDestroy(() => {
        if (unlisten) unlisten();
    });
</script>

<div class="h-screen w-screen flex">
    <slot />
</div>
