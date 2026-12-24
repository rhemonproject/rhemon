<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import Eye from '@lucide/svelte/icons/eye';
	import PanelLeft from '@lucide/svelte/icons/panel-left';
	import PanelRight from '@lucide/svelte/icons/panel-right';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { resolveArticlePath } from '#lib/features/articles/address.ts';
	import { EDIT_ROUTES } from '../editor-routes.ts';
	import { getStudioSession } from '../session/studio-session.svelte.ts';
	import { tooltip } from '../ui/tooltip.ts';
	import MenuList from '../ui/MenuList.svelte';
	import Segmented from '../ui/Segmented.svelte';
	import AccountButton from './AccountButton.svelte';
	import BrandMark from './BrandMark.svelte';
	import CommandButton from './CommandButton.svelte';
	import DocumentTitle from './DocumentTitle.svelte';
	import { createMenus } from './menus.ts';
	import PublishButton from './PublishButton.svelte';
	import { switchEditor } from './switch-editor.ts';

	let { drawers = false }: { drawers?: boolean } = $props();

	const session = getStudioSession();
	const { editor, commands } = session;

	type EditorSurface = 'simple' | 'canvas';

	const openSimpleEditor = session.profile
		? undefined
		: () => void switchEditor(session, EDIT_ROUTES);

	const menus = createMenus(session, {
		newArticle: () => void goto(resolve('/studio/drafts/new')),
		editProfile: session.profile ? undefined : () => void goto(resolve('/studio/drafts/profile')),
		get viewPublished() {
			if (session.profile) {
				const { published, account } = session.profile;
				if (published?.visibility !== 'public') return undefined;
				const path = resolve('/@[username]', { username: account.username });
				return () => void window.open(path, '_blank', 'noopener');
			}
			const id = session.articleId;
			if (id === undefined) return undefined;
			return () => void window.open(resolveArticlePath({ slug: id }), '_blank', 'noopener');
		},
		openSimpleEditor,
		exitStudio: () => {
			if (session.profile) {
				const { username } = session.profile.account;
				void goto(resolve('/@[username]', { username }));
				return;
			}
			const id = session.articleId;
			void goto(id === undefined ? resolve('/') : resolveArticlePath({ slug: id }));
		}
	});

	const SURFACES: readonly {
		value: EditorSurface;
		label: string;
		disabled?: boolean;
		reason?: string;
	}[] = [
		{
			value: 'simple',
			label: m.studio_mode_simple(),
			disabled: openSimpleEditor === undefined,
			reason: m.studio_mode_simple_profile_reason()
		},
		{ value: 'canvas', label: m.studio_mode_canvas() }
	];

	let openMenuId = $state<string | undefined>();
	let anchor = $state({ x: 0, y: 0 });
	let focusFirst = $state(false);
	let menubar: HTMLElement | undefined = $state();
	let tabStopId = $state(menus[0].id);

	const openMenu = $derived(menus.find((menu) => menu.id === openMenuId));

	function open(id: string, focus: boolean) {
		const button = menubar?.querySelector<HTMLElement>(`[data-menu-id="${id}"]`);
		const rect = button?.getBoundingClientRect();
		if (!rect) return;
		anchor = { x: rect.left, y: rect.bottom + 2 };
		focusFirst = focus;
		openMenuId = id;
	}

	function close(returnFocus: boolean) {
		const id = openMenuId;
		openMenuId = undefined;
		if (returnFocus && id) {
			menubar?.querySelector<HTMLElement>(`[data-menu-id="${id}"]`)?.focus();
		}
	}

	function navigate(direction: -1 | 1) {
		const index = menus.findIndex((menu) => menu.id === openMenuId);
		const next = menus[(index + direction + menus.length) % menus.length];
		open(next.id, true);
	}

	function handleWindowPointerDown(event: PointerEvent) {
		if (openMenuId === undefined) return;
		const target = event.target;
		if (target instanceof Element && target.closest('[data-menubar-root]')) return;
		close(false);
	}

	function focusTrigger(id: string) {
		menubar?.querySelector<HTMLElement>(`[data-menu-id="${id}"]`)?.focus();
	}

	function handleTriggerKeydown(event: KeyboardEvent, id: string) {
		const index = menus.findIndex((menu) => menu.id === id);
		const moveTo = (target: number) => {
			const next = menus[(target + menus.length) % menus.length];
			if (openMenuId === undefined) focusTrigger(next.id);
			else open(next.id, true);
		};
		const handlers: Record<string, () => void> = {
			ArrowDown: () => open(id, true),
			Enter: () => open(id, true),
			' ': () => open(id, true),
			ArrowRight: () => moveTo(index + 1),
			ArrowLeft: () => moveTo(index - 1),
			Home: () => moveTo(0),
			End: () => moveTo(menus.length - 1)
		};
		const handler = handlers[event.key];
		if (!handler) return;
		event.preventDefault();
		handler();
	}
</script>

<svelte:window onpointerdown={handleWindowPointerDown} onblur={() => close(false)} />

<header class="menubar" data-menubar-root>
	<div class="start">
		<div class="brand">
			<BrandMark />
			<span class="product">{m.studio_menubar_product()}</span>
		</div>

		<nav class="menus" bind:this={menubar} aria-label={m.studio_menubar_product()}>
			<div role="menubar" aria-label={m.studio_menubar_label()} class="menu-row">
				{#each menus as menu (menu.id)}
					<button
						type="button"
						class={['menu-trigger', { open: openMenuId === menu.id }]}
						role="menuitem"
						aria-haspopup="menu"
						aria-expanded={openMenuId === menu.id}
						tabindex={tabStopId === menu.id ? 0 : -1}
						data-menu-id={menu.id}
						onfocus={() => (tabStopId = menu.id)}
						onpointerdown={(event) => {
							if (event.button !== 0) return;
							event.preventDefault();
							if (openMenuId === menu.id) close(false);
							else open(menu.id, false);
						}}
						onpointerenter={() => {
							if (openMenuId !== undefined && openMenuId !== menu.id) open(menu.id, false);
						}}
						onkeydown={(event) => handleTriggerKeydown(event, menu.id)}
					>
						{menu.label}
					</button>
				{/each}
			</div>
		</nav>
		{#if drawers}
			<CommandButton id="toggle-left-panel" icon={PanelLeft} toggle />
		{/if}
	</div>

	<div class="document">
		<DocumentTitle />
	</div>

	<div class="end">
		{#if drawers}
			<CommandButton id="toggle-inspector" icon={PanelRight} toggle />
		{/if}
		<div class="surfaces">
			<Segmented
				label={m.studio_mode_label()}
				options={SURFACES}
				value="canvas"
				onchange={(surface: EditorSurface) => {
					if (surface === 'simple') openSimpleEditor?.();
				}}
			/>
		</div>
		<button
			type="button"
			class="preview"
			aria-pressed={editor.readerPreview}
			{@attach tooltip({
				label: m.studio_command_reader_preview(),
				shortcut: commands.shortcut('toggle-reader-preview'),
				detail: m.studio_menubar_preview_hint()
			})}
			onclick={() => commands.run('toggle-reader-preview')}
		>
			<Eye class="studio-icon" aria-hidden="true" />
			<span class={{ 'visually-hidden': drawers }}>{m.studio_menubar_preview()}</span>
		</button>
		<span class="divider" aria-hidden="true"></span>
		<PublishButton />
		<AccountButton />
	</div>

	{#if openMenu}
		<MenuList
			entries={openMenu.entries()}
			label={openMenu.label}
			x={anchor.x}
			y={anchor.y}
			{focusFirst}
			onclose={(reason) => close(reason !== 'select')}
			onnavigate={navigate}
		/>
	{/if}
</header>

<style>
	.menubar {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
		align-items: center;
		gap: var(--studio-gap-5);
		block-size: var(--studio-menubar-height);
		padding-inline: var(--studio-gap-4);
		border-block-end: 1px solid var(--studio-border);
		background-color: var(--studio-chrome);
	}

	.start,
	.end {
		display: flex;
		align-items: center;
		gap: var(--studio-gap-3);
		min-inline-size: 0;
	}

	.end {
		justify-content: flex-end;
	}

	.brand {
		display: flex;
		flex: none;
		align-items: center;
		gap: var(--studio-gap-4);
		padding-inline: var(--studio-gap-2) var(--studio-gap-4);
	}

	.product {
		color: var(--studio-text);
		font-size: var(--studio-font-size-title);
		font-weight: var(--font-weight-semibold);
	}

	.menu-row {
		display: flex;
		align-items: center;
	}

	.menu-trigger {
		block-size: var(--studio-control-height);
		padding-inline: var(--studio-gap-4);
		border-radius: var(--studio-radius);
		color: var(--studio-text-muted);
	}

	.menu-trigger:hover,
	.menu-trigger.open {
		background-color: var(--studio-hover);
		color: var(--studio-text);
	}

	.document {
		display: flex;
		justify-content: center;
		min-inline-size: 0;
	}

	.surfaces {
		flex: none;
	}

	.preview {
		display: inline-flex;
		flex: none;
		align-items: center;
		gap: var(--studio-gap-3);
		block-size: var(--studio-control-height);
		padding-inline: var(--studio-gap-3) var(--studio-gap-4);
		border-radius: var(--studio-radius);
		color: var(--studio-text-muted);
	}

	.preview:hover {
		background-color: var(--studio-hover);
		color: var(--studio-text);
	}

	.preview[aria-pressed='true'] {
		background-color: var(--studio-pressed);
		color: var(--studio-interaction-text);
	}

	.divider {
		flex: none;
		inline-size: 1px;
		block-size: var(--studio-divider-length);
		margin-inline: var(--studio-gap-2);
		background-color: var(--studio-border-strong);
	}
</style>
