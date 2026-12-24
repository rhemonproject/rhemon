<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale } from '#lib/paraglide/runtime.js';
	import { resolve } from '$app/paths';
	import { listSpecificLanguages } from '../drafts/languages.ts';
	import { findNextItem } from '../panels/insert/grid-navigation.ts';
	import {
		ARTICLE_TEMPLATES,
		hasTemplateEdition,
		selectTemplateEdition,
		type TemplateKey
	} from '../templates/registry.ts';
	import { describeTemplateQuery } from '../templates/template-start.ts';
	import TemplatePreview from './TemplatePreview.svelte';

	interface Props {
		headingId: string;
	}

	let { headingId }: Props = $props();

	const languageId = $props.id();
	const interfaceLanguage = getLocale();

	let language = $state(interfaceLanguage);
	let current = $state(0);
	let list: HTMLElement | undefined = $state();

	const languages = $derived(listSpecificLanguages(language));
	const translateHeadings = $derived(!hasTemplateEdition(language));

	function describePath(key: TemplateKey): string {
		return `${resolve('/studio/drafts/new')}?${describeTemplateQuery(key, language)}`;
	}

	function listCards(): HTMLElement[] {
		return [...(list?.querySelectorAll<HTMLElement>('[data-template]') ?? [])];
	}

	function handleKeydown(event: KeyboardEvent) {
		const cards = listCards();
		const boxes = cards.map((card) => card.getBoundingClientRect());
		const next = findNextItem(boxes, current, event.key);
		if (next === undefined) return;
		event.preventDefault();
		current = next;
		cards[next]?.focus();
	}
</script>

<div class="header">
	<h1 id={headingId}>{m.studio_menu_new_article()}</h1>
	<label class="language" for={languageId}>
		{m.studio_start_template_language()}
		<select id={languageId} bind:value={language}>
			{#each languages as option (option.value)}
				<option value={option.value}>{option.label}</option>
			{/each}
		</select>
	</label>
</div>

<ul class="templates" bind:this={list} aria-label={m.studio_start_templates_title()}>
	{#each ARTICLE_TEMPLATES as template, index (template.key)}
		<li>
			<!-- eslint-disable svelte/no-navigation-without-resolve -->
			<a
				class={['template', { current: index === current }]}
				href={describePath(template.key)}
				tabindex={index === current ? 0 : -1}
				data-template={template.key}
				onkeydown={handleKeydown}
				onfocus={() => (current = index)}
			>
				<TemplatePreview edition={selectTemplateEdition(template, interfaceLanguage)} />
				<span class="label">{template.label()}</span>
				<span class="description">{template.description()}</span>
			</a>
			<!-- eslint-enable svelte/no-navigation-without-resolve -->
		</li>
	{/each}
</ul>

{#if translateHeadings}
	<p class="note" role="status">{m.studio_start_template_translate()}</p>
{/if}

<style>
	.header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--studio-gap-3) var(--studio-gap-5);
	}

	h1 {
		margin: 0;
		font-size: var(--studio-font-size-lg);
		font-weight: var(--font-weight-semibold);
	}

	.language {
		display: flex;
		align-items: center;
		gap: var(--studio-gap-3);
		color: var(--studio-text-muted);
	}

	select {
		block-size: var(--studio-control-height);
		max-inline-size: var(--studio-start-language-width);
		padding-inline: var(--studio-gap-3);
		border: 1px solid var(--studio-border);
		border-radius: var(--studio-radius);
		background-color: var(--studio-raised);
		color: var(--studio-text);
	}

	.templates {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(var(--studio-start-template-width), 1fr));
		gap: var(--studio-gap-4);
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.template {
		display: flex;
		flex-direction: column;
		gap: var(--studio-gap-2);
		block-size: 100%;
		padding: var(--studio-gap-2) var(--studio-gap-2) var(--studio-gap-4);
		border: 1px solid transparent;
		border-radius: var(--studio-radius-lg);
		color: var(--studio-text);
		text-decoration: none;
		transition:
			background-color var(--studio-duration) var(--studio-easing),
			border-color var(--studio-duration) var(--studio-easing);
	}

	.template:hover {
		background-color: var(--studio-hover);
	}

	.template.current {
		border-color: var(--studio-interaction);
	}

	.template :global(.preview) {
		margin-block-end: var(--studio-gap-2);
	}

	.label {
		font-weight: var(--font-weight-semibold);
	}

	.description,
	.note {
		color: var(--studio-text-muted);
		font-size: var(--studio-font-size-sm);
		line-height: var(--line-height-snug);
	}

	.note {
		margin: 0;
	}
</style>
