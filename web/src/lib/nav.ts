// The app's sections. The sidebar, the mobile drawer and the bottom bar all
// read this list, so a new section is added in one place.

import { ChartColumn, CalendarClock, House, ReceiptText, Settings, ShoppingBasket, Target, Users } from '@lucide/svelte';
import type { Component } from 'svelte';
import type { MessageKey } from './i18n/index.svelte';

export interface NavItem {
	href: string;
	label: MessageKey;
	/** Shorter label for the phone's bottom bar. */
	short?: MessageKey;
	icon: Component;
	/** Shown in the phone's bottom bar (at most five). */
	bottom?: boolean;
	adminOnly?: boolean;
	/** In the lower group of the sidebar. */
	secondary?: boolean;
	/** Shows a count from `alerts`. */
	badge?: 'bills';
}

export const NAV: NavItem[] = [
	{ href: '/', label: 'nav.home', icon: House, bottom: true },
	{ href: '/entries', label: 'nav.entries', icon: ReceiptText, bottom: true },
	{ href: '/lists', label: 'nav.lists', icon: ShoppingBasket, bottom: true },
	{ href: '/bills', label: 'nav.bills', icon: CalendarClock, bottom: true, badge: 'bills' },
	{ href: '/plan', label: 'nav.plan', icon: Target, bottom: true },
	{ href: '/reports', label: 'nav.reports', icon: ChartColumn },
	{ href: '/admin', label: 'nav.members', icon: Users, adminOnly: true, secondary: true },
	{ href: '/settings', label: 'nav.settings', icon: Settings, secondary: true }
];

export function isActive(href: string, path: string): boolean {
	return href === '/' ? path === '/' : path === href || path.startsWith(href + '/');
}
