<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';

	interface Props extends Omit<HTMLButtonAttributes, 'class'> {
		primary?: boolean;
		publish?: boolean;
		children: Snippet;
	}

	let { primary = false, publish = false, type = 'button', children, ...rest }: Props = $props();
</script>

<button {type} class={['action', { primary, publish }]} {...rest}>{@render children()}</button>

<style>
	.action {
		min-block-size: var(--studio-control-height);
		padding-inline: var(--studio-gap-5);
		border: var(--border-width-thin) solid var(--studio-border-strong);
		border-radius: var(--studio-radius);
		background-color: var(--studio-raised);
		color: var(--studio-text);
		font-weight: var(--font-weight-semibold);
	}

	.action:hover:not(:disabled) {
		background-color: var(--studio-hover);
	}

	.action.primary {
		border-color: transparent;
		background-color: var(--studio-interaction);
		color: var(--studio-on-interaction);
	}

	.action.primary:hover:not(:disabled) {
		background-color: color-mix(in oklab, var(--studio-interaction) 90%, var(--studio-text));
	}

	.action.publish {
		border-color: transparent;
		background-color: var(--studio-action);
		color: var(--studio-on-action);
	}

	.action.publish:hover:not(:disabled) {
		background-color: var(--studio-action-hover);
	}

	.action:disabled {
		opacity: 0.55;
	}
</style>
