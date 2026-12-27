<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { formatRevisionDate } from '#lib/features/articles/format.ts';
	import { m } from '#lib/paraglide/messages.js';
	import type { Change } from './api.ts';
	import ChangeEntry from './ChangeEntry.svelte';
	import { groupChangesByDay, repeatsPreviousArticle, summarizeChangeDay } from './day.ts';

	interface Props {
		changes: readonly Change[];
		showsActor?: boolean;
		continuesFromNewer?: boolean;
		continuesToOlder?: boolean;
	}

	let {
		changes,
		showsActor = true,
		continuesFromNewer = false,
		continuesToOlder = false
	}: Props = $props();

	const days = $derived(groupChangesByDay(changes));
</script>

<div class="change-log">
	<div class={['days', { 'with-actor': showsActor }]}>
		{#each days as day, dayIndex (day.day)}
			{@const summary = summarizeChangeDay(day)}
			{@const partial =
				(continuesFromNewer && dayIndex === 0) ||
				(continuesToOlder && dayIndex === days.length - 1)}
			<section class="day">
				<header>
					<h2>
						<time datetime={day.day}>{formatRevisionDate(day.timestamp)}</time>
					</h2>
					<p class="summary">
						{#if partial}
							<span class="scope">{m.changes_day_on_this_page()}</span>
						{/if}
						<span>{m.changes_day_changes({ count: summary.changes })}</span>
						{#if summary.createdArticles > 0}
							<span>{m.changes_day_created({ count: summary.createdArticles })}</span>
						{/if}
						{#if showsActor && summary.accounts > 0}
							<span>{m.changes_day_accounts({ count: summary.accounts })}</span>
						{/if}
					</p>
				</header>
				<ol>
					{#each day.changes as change, index (change.id)}
						{@const repeatsArticle = repeatsPreviousArticle(day.changes, index)}
						<li class={{ repeated: repeatsArticle }}>
							<ChangeEntry {change} {showsActor} {repeatsArticle} />
						</li>
					{/each}
				</ol>
			</section>
		{/each}
	</div>
</div>

<style>
	.change-log {
		container: change-log / inline-size;
		min-inline-size: 0;
	}

	.days {
		display: grid;
		grid-template-columns:
			[time] max-content [article] minmax(0, 1fr)
			[links] max-content;
		column-gap: var(--space-3);
	}

	.day,
	ol,
	li {
		display: grid;
		grid-template-columns: subgrid;
		grid-column: 1 / -1;
		min-inline-size: 0;
	}

	.day {
		border-block-start: var(--border-width-thin) solid var(--color-border);
	}

	.day:first-child {
		border-block-start-color: var(--color-rule);
	}

	.day + .day {
		margin-block-start: var(--space-5);
	}

	header {
		position: sticky;
		inset-block-start: 0;
		z-index: 1;
		display: flex;
		flex-wrap: wrap;
		grid-column: 1 / -1;
		align-items: baseline;
		justify-content: space-between;
		gap: 0 var(--space-4);
		padding-block: var(--space-2);
		border-block-end: var(--border-width-thin) solid var(--color-border);
		background-color: var(--color-background);
	}

	h2 {
		font-size: var(--font-size-md);
		font-weight: var(--font-weight-semibold);
	}

	.summary {
		color: var(--color-text-muted);
		font-size: var(--font-size-meta);
	}

	.summary span:not(:last-child, .scope)::after {
		content: '·' / '';
		margin-inline-start: var(--space-1);
	}

	li:hover :global(.links a),
	li:focus-within :global(.links a) {
		color: var(--color-accent);
	}

	ol {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		padding-block: var(--space-2);
	}

	li + li {
		border-block-start: var(--border-width-thin) solid var(--color-border);
	}

	@container change-log (34rem <= width < 56rem) {
		.days {
			grid-template-columns:
				[time] max-content [article] fit-content(16rem)
				[act] minmax(0, 1fr) [links] max-content;
			column-gap: var(--space-4);
		}

		li {
			padding-block: var(--space-1);
		}
	}

	@container change-log (width >= 56rem) {
		.days {
			grid-template-columns:
				[time] max-content [article] fit-content(14rem)
				[kind] max-content [notes] minmax(0, 1fr)
				[links] max-content;
			column-gap: var(--space-4);
		}

		.with-actor {
			grid-template-columns:
				[time] max-content [article] fit-content(14rem)
				[kind] max-content [actor] fit-content(10rem)
				[notes] minmax(0, 1fr) [links] max-content;
		}

		li {
			padding-block: calc(var(--space-1) / 2);
		}

		li.repeated {
			border-block-start: none;
		}
	}
</style>
