<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { getLocale } from '#lib/paraglide/runtime.js';
	import { m } from '#lib/paraglide/messages.js';
	import Search from '@lucide/svelte/icons/search';
	import { formatRevisionTimestamp } from '#lib/features/articles/format.ts';
	import { STUDIO_ROUTES } from '../editor-routes.ts';
	import { resolveDraftPath } from '../drafts/draft-entries.ts';
	import { describeLanguage } from '../drafts/languages.ts';
	import SelectField from '../ui/SelectField.svelte';
	import {
		filterDocuments,
		listSectionStatuses,
		type DocumentStatus,
		type StartDocument,
		type StartLocation,
		type StartSection
	} from './start-documents.ts';

	interface Props {
		section: StartSection;
		documents: readonly StartDocument[];
		emptyText: string;
	}

	let { section, documents, emptyText }: Props = $props();

	const STATUS_LABELS: Readonly<Record<DocumentStatus, string>> = {
		unsaved: m.studio_start_status_unsaved(),
		new: m.studio_drafts_kind_new(),
		translation: m.studio_start_status_translation(),
		changes: m.studio_start_status_changes(),
		profile: m.studio_document_kind_profile(),
		published: m.studio_start_status_published()
	};
	const ALL_STATUSES = Object.keys(STATUS_LABELS) as DocumentStatus[];
	const searchId = $props.id();

	let query = $state('');
	let status = $state<DocumentStatus | 'all'>('all');

	const statuses = $derived(listSectionStatuses(section) ?? ALL_STATUSES);
	const statusOptions = $derived([
		{ value: 'all' as const, label: m.studio_start_filter_all() },
		...statuses.map((value) => ({ value, label: STATUS_LABELS[value] }))
	]);
	const visible = $derived(
		filterDocuments(
			documents,
			{ section, query, status: statuses.includes(status as DocumentStatus) ? status : 'all' },
			getLocale()
		)
	);
	const sectionEmpty = $derived(
		filterDocuments(documents, { section, query: '', status: 'all' }, getLocale()).length === 0
	);

	function resolvePath(location: StartLocation): string {
		return location.kind === 'published'
			? STUDIO_ROUTES.article(location.articleId)
			: resolveDraftPath(location, STUDIO_ROUTES);
	}
</script>

{#if sectionEmpty}
	<p class="empty">{emptyText}</p>
{:else}
	<div class="tools">
		<div class="search">
			<label for={searchId} class="visually-hidden">{m.studio_start_search()}</label>
			<Search class="studio-icon" aria-hidden="true" />
			<input
				id={searchId}
				type="search"
				placeholder={m.studio_start_search()}
				autocomplete="off"
				bind:value={query}
			/>
		</div>
		{#if statuses.length > 1}
			<div class="filter">
				<SelectField
					label={m.studio_start_filter()}
					hiddenLabel
					options={statusOptions}
					value={status}
					onchange={(value: DocumentStatus | 'all') => (status = value)}
				/>
			</div>
		{/if}
	</div>
	{#if visible.length === 0}
		<p class="empty" role="status">{m.studio_start_no_match()}</p>
	{:else}
		<table>
			<thead>
				<tr>
					<th scope="col">{m.studio_start_column_title()}</th>
					<th scope="col">{m.studio_start_column_language()}</th>
					<th scope="col">{m.studio_start_column_status()}</th>
					<th scope="col" class="changed">{m.studio_start_column_changed()}</th>
				</tr>
			</thead>
			<tbody>
				{#each visible as document (document.key)}
					<tr>
						<th scope="row" class="title">
							<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
							<a href={resolvePath(document.location)}>
								{document.title.trim() || m.studio_untitled()}
							</a>
						</th>
						<td>{document.language === undefined ? '' : describeLanguage(document.language)}</td>
						<td class={['status', document.status]}>{STATUS_LABELS[document.status]}</td>
						<td class="changed">{formatRevisionTimestamp(document.updatedAt)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{/if}
{/if}

<style>
	.empty {
		max-inline-size: var(--studio-start-text-width);
		margin: 0;
		color: var(--studio-text-muted);
	}

	.tools {
		display: flex;
		flex-wrap: wrap;
		gap: var(--studio-gap-4);
		margin-block-end: var(--studio-gap-4);
	}

	.search {
		position: relative;
		display: flex;
		flex: 1 1 var(--studio-start-search-width);
		align-items: center;
		max-inline-size: var(--studio-start-search-width);
	}

	.search :global(.studio-icon) {
		position: absolute;
		inset-inline-start: var(--studio-gap-4);
		inline-size: var(--studio-icon-size-sm);
		block-size: var(--studio-icon-size-sm);
		color: var(--studio-text-subtle);
		pointer-events: none;
	}

	input {
		inline-size: 100%;
		block-size: var(--studio-control-height);
		padding-inline: calc(var(--studio-gap-4) * 2 + var(--studio-icon-size-sm)) var(--studio-gap-4);
		border: 1px solid transparent;
		border-radius: var(--studio-radius);
		background-color: var(--studio-field);
		color: var(--studio-text);
		font: inherit;
	}

	input:hover {
		background-color: var(--studio-field-hover);
	}

	input:focus-visible {
		border-color: var(--studio-interaction);
		outline: none;
	}

	.filter {
		inline-size: var(--studio-context-select-width);
	}

	table {
		inline-size: 100%;
		border-collapse: collapse;
	}

	th,
	td {
		padding: var(--studio-gap-4) var(--studio-gap-5);
		border-block-end: 1px solid var(--studio-border);
		text-align: start;
		vertical-align: baseline;
	}

	thead th {
		padding-block: var(--studio-gap-3);
		color: var(--studio-text-subtle);
		font-size: var(--studio-font-size-sm);
		font-weight: var(--font-weight-medium);
	}

	tbody tr:hover {
		background-color: var(--studio-hover);
	}

	.title {
		inline-size: 45%;
		font-weight: var(--font-weight-semibold);
	}

	.title a {
		color: var(--studio-text);
		text-decoration: none;
	}

	.title a:hover {
		text-decoration: underline;
	}

	td {
		color: var(--studio-text-muted);
	}

	.status.unsaved {
		color: var(--studio-warning);
	}

	.changed {
		text-align: end;
		white-space: nowrap;
	}
</style>
