<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import '../studio.css';
	import PanelLeftOpen from '@lucide/svelte/icons/panel-left-open';
	import PanelRightOpen from '@lucide/svelte/icons/panel-right-open';
	import { onMount, tick } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import BreakpointOverview from '../canvas/view/BreakpointOverview.svelte';
	import StudioCanvas from '../canvas/view/StudioCanvas.svelte';
	import { listenForClipboardEvents } from '../clipboard/clipboard-events.ts';
	import { refuseFileDrop } from '../media/media-transfer.ts';
	import DeleteMediaDialog from '../media/view/DeleteMediaDialog.svelte';
	import ReleaseDialog from '../media/view/ReleaseDialog.svelte';
	import { getStudioSession } from '../session/studio-session.svelte.ts';
	import SourceDialogs from '../sources/SourceDialogs.svelte';
	import IconButton from '../ui/IconButton.svelte';
	import AlphaNotice from './AlphaNotice.svelte';
	import ContextBar from './ContextBar.svelte';
	import ContextMenu from './ContextMenu.svelte';
	import InspectorPanel from './InspectorPanel.svelte';
	import LeftPanel from './LeftPanel.svelte';
	import MenuBar from './MenuBar.svelte';
	import DraftDecisionDialog from './DraftDecisionDialog.svelte';
	import RedactionNoticeDialog from './RedactionNoticeDialog.svelte';
	import OpenArticleDialog from './OpenArticleDialog.svelte';
	import PublishDialog from './PublishDialog.svelte';
	import CreateTranslationDialog from '../translations/CreateTranslationDialog.svelte';
	import { isActivatable, isTextEntry } from './keyboard.ts';
	import ShortcutsDialog from './ShortcutsDialog.svelte';
	import StatusBar from './StatusBar.svelte';
	import ToolRail from './ToolRail.svelte';

	const session = getStudioSession();
	const { commands, drawing, interaction } = session;
	const elementCount = $derived(Object.keys(session.editor.store.committedDocument.nodes).length);

	const DRAWER_QUERY = 'max-width: 74.99rem';
	const drawers = new MediaQuery(DRAWER_QUERY);
	let drawerMode: boolean | undefined;

	$effect(() => {
		const narrow = drawers.current;
		if (narrow === drawerMode) return;
		if (drawerMode !== undefined || narrow) {
			session.panels.leftOpen = !narrow;
			session.panels.inspectorOpen = !narrow;
		}
		drawerMode = narrow;
	});

	function closeDrawerAround(target: EventTarget | null): boolean {
		if (!drawers.current || !(target instanceof Element)) return false;
		if (target.closest('.left-panel')) {
			focusDrawerToggle('toggle-left-panel');
			session.panels.leftOpen = false;
			return true;
		}
		if (target.closest('.inspector-panel')) {
			focusDrawerToggle('toggle-inspector');
			session.panels.inspectorOpen = false;
			return true;
		}
		return false;
	}

	function focusDrawerToggle(commandId: string) {
		document.querySelector<HTMLElement>(`[data-command="${commandId}"]`)?.focus();
	}

	async function closeOverview(target: EventTarget | null) {
		const losesFocus =
			target === document.body ||
			(target instanceof Element && target.closest('.workspace') !== null);
		session.closeBreakpointOverview();
		if (!losesFocus) return;
		await tick();
		document.querySelector<HTMLElement>('[data-breakpoint-control] [aria-checked="true"]')?.focus();
	}

	onMount(() => {
		session.restoreTheme();
		session.restorePreferences();
		const disconnect = session.clipboard.shared.connect();
		const stopListening = listenForClipboardEvents(session);
		return () => {
			stopListening();
			disconnect();
		};
	});

	function handleKeydown(event: KeyboardEvent) {
		if (event.defaultPrevented || document.querySelector('dialog[open]')) return;
		if (session.breakpointOverview) {
			if (event.key !== 'Escape') return;
			event.preventDefault();
			void closeOverview(event.target);
			return;
		}
		const typing = isTextEntry(event.target);
		if (event.code === 'Space' && !isActivatable(event.target) && !typing) {
			event.preventDefault();
			interaction.spacePressed = true;
			return;
		}
		if (typing) {
			runWhileTyping(event);
			return;
		}
		if (event.key === 'Enter' && isActivatable(event.target)) return;
		if (event.key === 'Escape' && closeDrawerAround(event.target)) {
			event.preventDefault();
			return;
		}
		if (event.key === 'Escape' && interaction.cancel()) {
			event.preventDefault();
			return;
		}
		if (drawing.handleKey(event)) {
			event.preventDefault();
			return;
		}
		if (event.key === 'Escape' && session.tool !== 'select') {
			event.preventDefault();
			session.setTool('select');
			return;
		}
		const command = commands.findByKeystroke(event);
		if (!command) return;
		event.preventDefault();
		if (command.isAvailable()) command.run();
	}

	function runWhileTyping(event: KeyboardEvent) {
		const command = commands.findByKeystroke(event);
		if (!command?.whileTyping) return;
		event.preventDefault();
		if (event.target instanceof HTMLInputElement) event.target.blur();
		if (command.isAvailable()) command.run();
	}

	function handleKeyup(event: KeyboardEvent) {
		if (event.code === 'Space') interaction.spacePressed = false;
	}
</script>

<svelte:window
	onkeydown={handleKeydown}
	onkeyup={handleKeyup}
	onblur={() => (interaction.spacePressed = false)}
	ondragover={refuseFileDrop}
	ondrop={refuseFileDrop}
/>

<div
	class="studio shell"
	data-studio-theme={session.theme}
	data-studio-density={session.density}
	style:--left-width="{session.panels.leftOpen ? session.panels.leftWidth : 0}px"
	style:--inspector-width="{session.panels.inspectorOpen ? session.panels.inspectorWidth : 0}px"
>
	<MenuBar drawers={drawers.current} />
	<ContextBar />
	<AlphaNotice {elementCount} />
	<div class={['workbench', { drawers: drawers.current }]}>
		<ToolRail />
		{#if session.panels.leftOpen}
			<LeftPanel />
		{:else}
			<span></span>
		{/if}
		<main class="workspace" aria-label={m.studio_shell_workspace()}>
			<StudioCanvas />
			{#if session.breakpointOverview}
				<BreakpointOverview />
			{/if}
			{#if !session.panels.leftOpen && !drawers.current}
				<div class="reopen start">
					<IconButton
						icon={PanelLeftOpen}
						label={m.studio_shell_show_panel()}
						size="sm"
						placement="right"
						shortcut={commands.shortcut('toggle-left-panel')}
						onclick={() => (session.panels.leftOpen = true)}
					/>
				</div>
			{/if}
			{#if !session.panels.inspectorOpen && !drawers.current}
				<div class="reopen end">
					<IconButton
						icon={PanelRightOpen}
						label={m.studio_shell_show_inspector()}
						size="sm"
						placement="left"
						shortcut={commands.shortcut('toggle-inspector')}
						onclick={() => (session.panels.inspectorOpen = true)}
					/>
				</div>
			{/if}
		</main>
		{#if session.panels.inspectorOpen}
			<InspectorPanel />
		{:else}
			<span></span>
		{/if}
	</div>
	<StatusBar />
	{#if session.contextMenu}
		<ContextMenu request={session.contextMenu} />
	{/if}
	{#if session.shortcutsOpen}
		<ShortcutsDialog />
	{/if}
	{#if session.openArticleOpen}
		<OpenArticleDialog />
	{/if}
	{#if session.publishOpen}
		<PublishDialog placement="end" />
	{/if}
	{#if session.translationOpen && session.articleId !== undefined}
		<CreateTranslationDialog articleId={session.articleId} />
	{/if}
	{#each session.mediaDialog ? [session.mediaDialog] : [] as request (request)}
		{@const MediaDialog = request.kind === 'release' ? ReleaseDialog : DeleteMediaDialog}
		<MediaDialog mediaId={request.mediaId} onclose={() => session.closeMediaDialog(request)} />
	{/each}
	{#each session.sources.dialog ? [session.sources.dialog] : [] as request (request)}
		<SourceDialogs {request} />
	{/each}
	{#if session.redactionNoticeOpen}
		<RedactionNoticeDialog />
	{/if}
	{#if session.draftDecisionOpen && session.sync.pause}
		<DraftDecisionDialog pause={session.sync.pause} />
	{/if}
</div>

<style>
	.shell {
		position: fixed;
		inset: 0;
		display: grid;
		grid-template-rows:
			var(--studio-menubar-height) var(--studio-contextbar-height) auto minmax(0, 1fr)
			var(--studio-statusbar-height);
		overflow: clip;
		user-select: none;
	}

	.workbench {
		position: relative;
		display: grid;
		grid-template-columns:
			var(--studio-toolrail-width) var(--left-width) minmax(0, 1fr)
			var(--inspector-width);
		grid-template-rows: minmax(0, 1fr);
		min-block-size: 0;
	}

	.drawers {
		grid-template-columns: var(--studio-toolrail-width) 0 minmax(0, 1fr) 0;
	}

	.drawers > :global(.left-panel),
	.drawers > :global(.inspector-panel) {
		position: absolute;
		inset-block: 0;
		z-index: var(--studio-layer-drawer);
		box-shadow: var(--studio-shadow-drawer);
	}

	.drawers > :global(.left-panel) {
		inset-inline-start: var(--studio-toolrail-width);
		inline-size: var(--left-width);
	}

	.drawers > :global(.inspector-panel) {
		inset-inline-end: 0;
		inline-size: var(--inspector-width);
	}

	.workspace {
		position: relative;
		min-inline-size: 0;
		min-block-size: 0;
	}

	.reopen {
		position: absolute;
		inset-block-start: calc(var(--studio-ruler-size) + var(--studio-gap-4));
		z-index: var(--studio-layer-chrome);
		border-radius: var(--studio-radius);
		background-color: var(--studio-panel);
		box-shadow: 0 0 0 1px var(--studio-border);
	}

	.reopen.start {
		inset-inline-start: calc(var(--studio-ruler-size) + var(--studio-gap-4));
	}

	.reopen.end {
		inset-inline-end: var(--studio-gap-4);
	}

	.shell :global(input),
	.shell :global(textarea) {
		user-select: text;
	}
</style>
