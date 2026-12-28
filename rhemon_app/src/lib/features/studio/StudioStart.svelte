<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import './studio.css';
	import { onMount } from 'svelte';
	import { resolve } from '$app/paths';
	import { resolveSignInPath } from '#lib/features/auth/return-path.ts';
	import { loadChangePage, type ChangePage } from '#lib/features/changes/api.ts';
	import { CHANGES_PAGE_SIZE, NO_FILTER } from '#lib/features/changes/query.ts';
	import { draftApi, type DraftApi } from '#lib/features/drafts/api.ts';
	import type { ApiOutcome } from '#lib/api/client.ts';
	import { loadOwnDrafts, type DraftEntry, type DraftListing } from './drafts/draft-entries.ts';
	import { localDrafts, type LocalDrafts } from './drafts/local-drafts.ts';
	import { describeFailure } from './drafts/messages.ts';
	import OpenArticleForm from './drafts/OpenArticleForm.svelte';
	import { readStoredTheme, SystemColorScheme } from './session/studio-theme.ts';
	import AccountButton from './shell/AccountButton.svelte';
	import BrandMark from './shell/BrandMark.svelte';
	import DocumentTable from './start/DocumentTable.svelte';
	import StartCards from './start/StartCards.svelte';
	import TemplatePicker from './start/TemplatePicker.svelte';
	import {
		combineDocuments,
		describeDraftDocument,
		describePublishedDocuments,
		type StartDocument,
		type StartSection
	} from './start/start-documents.ts';
	import { keepTemplateHints } from './templates/template-hints.ts';
	import ActionButton from './ui/ActionButton.svelte';
	import Dialog from './ui/Dialog.svelte';

	type LoadPublished = (username: string) => Promise<ApiOutcome<ChangePage>>;

	interface Props {
		api?: DraftApi;
		local?: LocalDrafts;
		loadPublished?: LoadPublished;
	}

	let {
		api = draftApi,
		local = localDrafts,
		loadPublished = (username) =>
			loadChangePage(
				fetch,
				{ kind: 'account', username },
				{ ...NO_FILTER, cursor: null },
				CHANGES_PAGE_SIZE
			)
	}: Props = $props();

	const SECTIONS: readonly { id: StartSection; label: string; empty: string }[] = [
		{ id: 'recent', label: m.studio_start_section_recent(), empty: m.studio_start_empty_recent() },
		{ id: 'drafts', label: m.studio_start_section_drafts(), empty: m.studio_start_empty_drafts() },
		{
			id: 'published',
			label: m.studio_start_section_published(),
			empty: m.studio_start_empty_published()
		},
		{
			id: 'profile',
			label: m.studio_start_section_profile(),
			empty: m.studio_start_empty_profile()
		}
	];

	const colorScheme = new SystemColorScheme();
	const headingId = $props.id();

	let section = $state<StartSection>('recent');
	let listing = $state.raw<DraftListing | undefined>();
	let published = $state.raw<StartDocument[]>([]);
	let publishedFailure = $state<string>();
	let dialog = $state<'open' | 'translate'>();

	const active = $derived(SECTIONS.find(({ id }) => id === section) ?? SECTIONS[0]);
	const documents = $derived(
		listing?.kind === 'ready'
			? combineDocuments(listing.entries.map(describeDraftDocument), published)
			: []
	);

	function listDraftIds(entries: readonly DraftEntry[]): string[] {
		return entries.flatMap(({ location }) => {
			if (location.kind === 'draft') return [location.draftId];
			return location.kind === 'new' ? [location.id] : [];
		});
	}

	async function load() {
		listing = undefined;
		publishedFailure = undefined;
		const loaded = await loadOwnDrafts(api, local);
		if (loaded.kind === 'ready') {
			keepTemplateHints(loaded.account.id, listDraftIds(loaded.entries));
			const changes = await loadPublished(loaded.account.username);
			published = changes.ok ? describePublishedDocuments(changes.value.changes) : [];
			if (!changes.ok) publishedFailure = describeFailure(changes.failure);
		}
		listing = loaded;
	}

	onMount(() => void load());
</script>

<div
	class="studio start"
	data-studio-theme={colorScheme.resolve(readStoredTheme())}
	data-studio-density="comfortable"
>
	<header class="bar">
		<a class="brand" href={resolve('/')} aria-label={m.studio_start_exit()}>
			<BrandMark />
		</a>
		<span class="product">{m.studio_menubar_product()}</span>
		<span class="spacer"></span>
		<AccountButton />
	</header>

	<nav class="navigation" aria-label={m.studio_start_navigation()}>
		<ul>
			{#each SECTIONS as item (item.id)}
				<li>
					<button
						type="button"
						class={['section', { current: item.id === section }]}
						aria-current={item.id === section ? 'true' : undefined}
						onclick={() => (section = item.id)}
					>
						{item.label}
					</button>
				</li>
			{/each}
		</ul>
	</nav>

	<main class="content">
		<section class="new" aria-labelledby="{headingId}-new">
			<TemplatePicker headingId="{headingId}-new" />
		</section>

		<section class="more" aria-labelledby="{headingId}-more">
			<h2 id="{headingId}-more">{m.studio_start_more()}</h2>
			<StartCards
				onopenarticle={() => (dialog = 'open')}
				ontranslate={() => (dialog = 'translate')}
			/>
		</section>

		<section class="documents" aria-labelledby="{headingId}-documents" aria-busy={!listing}>
			<h2 id="{headingId}-documents">{active.label}</h2>
			{#if !listing}
				<p class="note">{m.studio_drafts_loading()}</p>
			{:else if listing.kind === 'signed-out'}
				<p class="note">
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a href={resolveSignInPath(resolve('/studio'))}>{m.studio_action_sign_in()}</a>
					{m.studio_drafts_sign_in_rest()}
				</p>
			{:else if listing.kind === 'failed'}
				<div class="failed" role="alert">
					<p>{m.studio_drafts_failed({ message: describeFailure(listing.failure) })}</p>
					<ActionButton onclick={() => void load()}>{m.studio_action_try_again()}</ActionButton>
				</div>
			{:else}
				{#if publishedFailure && (section === 'published' || section === 'recent')}
					<p class="note" role="status">
						{m.studio_start_published_failed({ message: publishedFailure })}
					</p>
				{/if}
				{#key section}
					<DocumentTable {section} {documents} emptyText={active.empty} />
				{/key}
			{/if}
		</section>
	</main>

	{#if dialog}
		<Dialog
			title={dialog === 'translate'
				? m.studio_start_translate_title()
				: m.studio_command_open_article()}
			onclose={() => (dialog = undefined)}
		>
			<OpenArticleForm purpose={dialog === 'translate' ? 'translate' : 'edit'} />
		</Dialog>
	{/if}
</div>

<style>
	.start {
		position: fixed;
		inset: 0;
		display: grid;
		grid-template-columns: var(--studio-start-navigation-width) minmax(0, 1fr);
		grid-template-rows: var(--studio-menubar-height) minmax(0, 1fr);
		background-color: var(--studio-panel);
		font-size: var(--studio-font-size);
		line-height: var(--line-height-snug);
	}

	.bar {
		display: flex;
		grid-column: 1 / -1;
		align-items: center;
		gap: var(--studio-gap-4);
		padding-inline: var(--studio-gap-5);
		border-block-end: 1px solid var(--studio-border);
		background-color: var(--studio-chrome);
	}

	.brand {
		display: grid;
		place-items: center;
		padding: var(--studio-gap-2);
		border-radius: var(--studio-radius);
	}

	.brand:hover {
		background-color: var(--studio-hover);
	}

	.product {
		color: var(--studio-text);
		font-size: var(--studio-font-size-title);
		font-weight: var(--font-weight-semibold);
	}

	.spacer {
		flex: 1;
	}

	.navigation {
		padding: var(--studio-gap-5) var(--studio-gap-4);
		border-inline-end: 1px solid var(--studio-border);
		background-color: var(--studio-chrome);
	}

	.navigation ul {
		display: grid;
		gap: var(--studio-gap-1);
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.section {
		inline-size: 100%;
		block-size: var(--studio-control-height);
		padding-inline: var(--studio-gap-4);
		border-radius: var(--studio-radius);
		color: var(--studio-text-muted);
		text-align: start;
	}

	.section:hover {
		background-color: var(--studio-hover);
		color: var(--studio-text);
	}

	.section.current {
		background-color: var(--studio-selection-row);
		color: var(--studio-text);
		font-weight: var(--font-weight-semibold);
	}

	.content {
		display: grid;
		align-content: start;
		gap: var(--studio-gap-7);
		overflow-y: auto;
		padding: var(--studio-gap-7) var(--studio-gap-7) var(--studio-gap-8);
	}

	.content > section {
		display: grid;
		gap: var(--studio-gap-5);
		inline-size: 100%;
		max-inline-size: var(--studio-start-content-width);
	}

	h2 {
		margin: 0;
		font-size: var(--studio-font-size-lg);
		font-weight: var(--font-weight-semibold);
	}

	.note {
		margin: 0;
		color: var(--studio-text-muted);
	}

	.note a {
		color: var(--studio-interaction-text);
	}

	.failed {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--studio-gap-4);
	}

	.failed p {
		margin: 0;
	}
</style>
