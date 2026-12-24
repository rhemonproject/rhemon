<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import Columns3 from '@lucide/svelte/icons/columns-3';
	import Grid2x2 from '@lucide/svelte/icons/grid-2x2';
	import Maximize from '@lucide/svelte/icons/maximize';
	import Monitor from '@lucide/svelte/icons/monitor';
	import Redo2 from '@lucide/svelte/icons/redo-2';
	import RulerIcon from '@lucide/svelte/icons/ruler';
	import Smartphone from '@lucide/svelte/icons/smartphone';
	import Tablet from '@lucide/svelte/icons/tablet';
	import Undo2 from '@lucide/svelte/icons/undo-2';
	import ZoomIn from '@lucide/svelte/icons/zoom-in';
	import ZoomOut from '@lucide/svelte/icons/zoom-out';
	import { acceptsStyleGroup } from '#lib/features/documents/node-style.ts';
	import type { Breakpoint } from '#lib/features/documents/types.ts';
	import FillSection from '../inspector/FillSection.svelte';
	import GroupLayoutSection from '../inspector/GroupLayoutSection.svelte';
	import LayerOrderButtons from '../inspector/LayerOrderButtons.svelte';
	import { resolveSelectionKind } from '../inspector/selection-kind.ts';
	import { getStudioSession } from '../session/studio-session.svelte.ts';
	import BorderSection from '../style/BorderSection.svelte';
	import TypographySection from '../style/TypographySection.svelte';
	import IconButton from '../ui/IconButton.svelte';
	import Segmented from '../ui/Segmented.svelte';
	import CommandButton from './CommandButton.svelte';
	import { describeRedo, describeUndo } from './menus.ts';

	const session = getStudioSession();
	const { editor, commands } = session;

	const BREAKPOINT_OPTIONS = [
		{ value: 'wide', label: m.studio_breakpoint_wide(), icon: Monitor },
		{ value: 'medium', label: m.studio_breakpoint_medium(), icon: Tablet },
		{ value: 'compact', label: m.studio_breakpoint_compact(), icon: Smartphone }
	] as const satisfies readonly { value: Breakpoint; label: string; icon: typeof Monitor }[];

	const ids = $derived(editor.selectedIds);
	const nodes = $derived(ids.map((id) => editor.document.nodes[id]));
	const kind = $derived(resolveSelectionKind(nodes));
	const typography = $derived(
		nodes.length > 0 && nodes.every((node) => acceptsStyleGroup(node, 'typography'))
	);
</script>

<div class="context-bar" role="group" aria-label={m.studio_context_bar_label()}>
	<div class="cluster">
		<IconButton
			icon={Undo2}
			label={describeUndo(editor.store.undoLabel)}
			shortcut={commands.shortcut('undo')}
			disabled={editor.store.undoLabel === undefined}
			reason={m.studio_menubar_nothing_to_undo()}
			onclick={() => commands.run('undo')}
		/>
		<IconButton
			icon={Redo2}
			label={describeRedo(editor.store.redoLabel)}
			shortcut={commands.shortcut('redo')}
			disabled={editor.store.redoLabel === undefined}
			reason={m.studio_menubar_nothing_to_redo()}
			onclick={() => commands.run('redo')}
		/>
	</div>
	<span class="divider" aria-hidden="true"></span>
	{#if editor.selectedIds.length === 0}
		<div class="cluster">
			<div class="breakpoints">
				<Segmented
					label={m.studio_menu_breakpoint()}
					options={BREAKPOINT_OPTIONS}
					value={editor.breakpoint}
					iconOnly
					onchange={(breakpoint: Breakpoint) => session.setBreakpoint(breakpoint)}
				/>
			</div>
		</div>
		<span class="divider" aria-hidden="true"></span>
		<div class="cluster">
			<CommandButton id="toggle-column-grid" icon={Columns3} toggle />
			<CommandButton id="toggle-rulers" icon={RulerIcon} toggle />
			<CommandButton id="toggle-dot-grid" icon={Grid2x2} toggle />
		</div>
		<span class="divider" aria-hidden="true"></span>
		<div class="cluster">
			<CommandButton id="zoom-out" icon={ZoomOut} />
			<CommandButton id="zoom-to-fit" icon={Maximize} />
			<CommandButton id="zoom-in" icon={ZoomIn} />
		</div>
	{:else}
		<LayerOrderButtons />
		{#if kind === 'shape'}
			<span class="divider" aria-hidden="true"></span>
			<FillSection {ids} variant="toolbar" />
			<span class="divider" aria-hidden="true"></span>
			<BorderSection {ids} variant="toolbar" />
		{:else if kind === 'group' && ids.length === 1}
			<span class="divider" aria-hidden="true"></span>
			<GroupLayoutSection id={ids[0]} variant="toolbar" />
		{:else if typography}
			<span class="divider" aria-hidden="true"></span>
			<TypographySection {ids} variant="toolbar" />
		{/if}
	{/if}
</div>

<style>
	.context-bar {
		display: flex;
		align-items: center;
		gap: var(--studio-gap-4);
		min-inline-size: 0;
		block-size: var(--studio-contextbar-height);
		padding-inline: var(--studio-gap-4);
		border-block-end: 1px solid var(--studio-border);
		background-color: var(--studio-chrome);
		overflow-x: auto;
		overflow-y: hidden;
		scrollbar-width: thin;
	}

	.cluster {
		display: flex;
		flex: none;
		align-items: center;
		gap: var(--studio-gap-1);
	}

	.breakpoints {
		inline-size: calc(3 * var(--studio-control-height) + var(--studio-gap-2));
	}

	.divider {
		flex: none;
		inline-size: 1px;
		block-size: var(--studio-divider-length);
		background-color: var(--studio-border-strong);
	}
</style>
