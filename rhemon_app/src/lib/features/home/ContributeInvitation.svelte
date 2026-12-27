<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import PenLine from '@lucide/svelte/icons/pen-line';
	import { RHEMON_STUDIO_ENABLED } from '$app/env/public';
	import { resolve } from '$app/paths';
	import { getAccountSession } from '#lib/features/auth/account-session.svelte.ts';
	import { resolveSignInPath } from '#lib/features/auth/return-path.ts';
	import { m } from '#lib/paraglide/messages.js';

	const session = getAccountSession();
	const newDraftPath = resolve('/edit/drafts/new');

	const action = $derived.by(() => {
		const signedIn = session.status === 'signed-in';
		if (RHEMON_STUDIO_ENABLED) {
			return {
				writes: true,
				label: m.home_write_article(),
				href: signedIn ? newDraftPath : resolveSignInPath(newDraftPath)
			};
		}
		return signedIn
			? undefined
			: { writes: false, label: m.auth_create_account_link(), href: resolve('/register') };
	});
</script>

<section class="contribute" aria-labelledby="contribute-heading">
	<div class="text">
		<h2 id="contribute-heading">{m.home_contribute_title()}</h2>
		<p>{m.home_contribute_text()}</p>
	</div>
	{#if action}
		<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
		<a class="action" href={action.href}>
			{#if action.writes}<PenLine class="action-icon" aria-hidden="true" />{/if}{action.label}
		</a>
	{/if}
</section>

<style>
	.contribute {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-4) var(--space-6);
		padding: var(--space-5);
		border-radius: var(--radius-lg);
		background-color: var(--color-surface-muted);
	}

	.text {
		display: grid;
		flex: 1 1 24rem;
		gap: var(--space-1);
	}

	h2 {
		font-size: var(--font-size-section);
	}

	p {
		max-inline-size: var(--measure-reading);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}

	.action {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		min-block-size: var(--size-control);
		padding-inline: var(--space-4);
		border-radius: var(--radius-md);
		background-color: var(--color-action);
		color: var(--color-on-action);
		font-weight: var(--font-weight-medium);
		text-decoration: none;
		transition: background-color var(--duration-fast) var(--easing-standard);
	}

	.action:hover {
		background-color: var(--color-action-hover);
	}

	.action :global(.action-icon) {
		flex: none;
		inline-size: var(--size-icon);
		block-size: var(--size-icon);
	}
</style>
