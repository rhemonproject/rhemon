<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import Shuffle from '@lucide/svelte/icons/shuffle';
	import { resolve } from '$app/paths';
	import { resolveArticlePath } from '#lib/features/articles/address.ts';
	import { displayArticleTitle, isTitleMissing } from '#lib/features/articles/title.ts';
	import { getContentDirection } from '#lib/features/documents/content-language.ts';
	import { formatLanguageName } from '#lib/features/documents/language-name.ts';
	import { m } from '#lib/paraglide/messages.js';
	import type { LanguageGroup } from './arrangement.ts';
	import HomeSection from './HomeSection.svelte';

	interface Props {
		groups: LanguageGroup[];
	}

	let { groups }: Props = $props();
</script>

<HomeSection id="discover" title={m.home_discover_title()}>
	<a class="random" href={resolve('/random')}>
		<Shuffle class="random-icon" aria-hidden="true" />
		<span class="random-text">
			<strong>{m.navigation_random_article()}</strong>
			<span>{m.home_discover_random()}</span>
		</span>
	</a>
	{#if groups.length > 0}
		<div class="languages">
			<h3>{m.home_discover_languages()}</h3>
			<dl>
				{#each groups as { language, articles } (language)}
					<div class="group">
						<dt>{formatLanguageName(language)}</dt>
						<dd>
							<ul>
								{#each articles as article (article.id)}
									{@const titleMissing = isTitleMissing(article.title)}
									<li>
										<a
											href={resolveArticlePath(article)}
											lang={titleMissing ? undefined : article.language}
											dir={titleMissing ? undefined : getContentDirection(article.language)}
										>
											{displayArticleTitle(article.title)}
										</a>
									</li>
								{/each}
							</ul>
						</dd>
					</div>
				{/each}
			</dl>
		</div>
	{/if}
</HomeSection>

<style>
	.random {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3) var(--space-4);
		border: var(--border-width-thin) solid var(--color-border);
		border-radius: var(--radius-md);
		color: var(--color-text);
		text-decoration: none;
		transition:
			border-color var(--duration-fast) var(--easing-standard),
			background-color var(--duration-fast) var(--easing-standard);
	}

	.random:hover {
		border-color: var(--color-control-border);
		background-color: var(--color-surface-muted);
	}

	.random :global(.random-icon) {
		flex: none;
		inline-size: var(--size-icon);
		block-size: var(--size-icon);
		color: var(--color-brand-text);
	}

	.random-text {
		display: grid;
		gap: calc(var(--space-1) / 2);
	}

	.random-text strong {
		font-weight: var(--font-weight-semibold);
	}

	.random-text span {
		color: var(--color-text-muted);
		font-size: var(--font-size-meta);
	}

	li a:hover {
		text-decoration: underline;
	}

	.languages {
		display: grid;
		gap: var(--space-2);
		margin-block-start: var(--space-3);
		container: discover-languages / inline-size;
	}

	h3 {
		color: var(--color-text-muted);
		font-size: var(--font-size-meta);
		font-weight: var(--font-weight-medium);
	}

	dl {
		display: grid;
		gap: var(--space-2);
		margin: 0;
	}

	.group {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-1) var(--space-4);
		align-items: baseline;
	}

	dt {
		font-size: var(--font-size-sm);
		font-weight: var(--font-weight-medium);
	}

	dd {
		margin: 0;
	}

	ul {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1) 0;
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: var(--font-size-sm);
	}

	li:not(:last-child)::after {
		content: '·' / '';
		padding-inline: var(--space-2);
		color: var(--color-text-muted);
	}

	li a {
		text-decoration: none;
		overflow-wrap: anywhere;
	}

	@container discover-languages (width >= 34rem) {
		.group {
			grid-template-columns: 8rem minmax(0, 1fr);
		}
	}
</style>
