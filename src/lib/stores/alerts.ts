import { writable } from 'svelte/store';
import type { Alert } from '$lib/bindings';

export const liveAlerts = writable<Alert[]>([]);
export const unreadAlertsCount = writable<number>(0);

export function addLiveAlert(alert: Alert) {
    liveAlerts.update(alerts => [alert, ...alerts]);
    unreadAlertsCount.update(n => n + 1);
}

export function clearLiveAlerts() {
    liveAlerts.set([]);
    unreadAlertsCount.set(0);
}
