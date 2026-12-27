<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { describeChangeKind, readChangeKindTone } from './kinds.ts';

	interface Props {
		kind: string;
	}

	let { kind }: Props = $props();
</script>

<span class={['change-kind', readChangeKindTone(kind)]}>{describeChangeKind(kind)}</span>

<style>
	.change-kind:not(.edited) {
		padding-inline: var(--space-1);
		border-radius: var(--radius-sm);
		font-size: var(--font-size-xs);
		font-weight: var(--font-weight-medium);
		white-space: nowrap;
	}

	.created {
		background-color: color-mix(in srgb, var(--color-success) 14%, transparent);
		color: var(--color-success);
	}

	.restored {
		background-color: color-mix(in srgb, var(--color-warning) 16%, transparent);
		color: var(--color-warning);
	}

	.translation {
		background-color: color-mix(in srgb, var(--color-accent) 12%, transparent);
		color: var(--color-accent);
	}

	.metadata {
		background-color: var(--color-surface-muted);
		color: var(--color-text-muted);
	}
</style>
