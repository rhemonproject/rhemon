<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import HelpCommonQuestions from '#lib/features/help/HelpCommonQuestions.svelte';
	import HelpFirstSteps from '#lib/features/help/HelpFirstSteps.svelte';
	import HelpFurtherHelp from '#lib/features/help/HelpFurtherHelp.svelte';
	import HelpHomeSection from '#lib/features/help/HelpHomeSection.svelte';
	import HelpPage from '#lib/features/help/HelpPage.svelte';
	import HelpTopicIndex from '#lib/features/help/HelpTopicIndex.svelte';
	import {
		COMMON_QUESTION_SLUGS,
		FEEDBACK_SLUG,
		FIRST_STEP_SLUGS,
		pickHelpArticles
	} from '#lib/features/help/home.ts';
	import { resolveHelpSearchPath } from '#lib/features/help/links.ts';
	import SearchForm from '#lib/features/search/SearchForm.svelte';
	import { m } from '#lib/paraglide/messages.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const commonQuestions = $derived(pickHelpArticles(data.topics, COMMON_QUESTION_SLUGS));
	const firstSteps = $derived(pickHelpArticles(data.topics, FIRST_STEP_SLUGS));
	const feedback = $derived(pickHelpArticles(data.topics, [FEEDBACK_SLUG])[0] ?? null);
</script>

<HelpPage description={m.help_description()}>
	<div class="help-home">
		<header class="welcome">
			<h1>{m.help_heading()}</h1>
			<p>{m.help_description()}</p>
			<div class="search">
				<SearchForm variant="prominent" action={resolveHelpSearchPath()} label={m.help_search()} />
			</div>
			<HelpCommonQuestions entries={commonQuestions} />
		</header>
		{#if firstSteps.length > 0}
			<HelpHomeSection
				id="first-steps"
				title={m.help_first_steps_title()}
				lead={m.help_first_steps_lead()}
			>
				<HelpFirstSteps entries={firstSteps} />
			</HelpHomeSection>
		{/if}
		<HelpHomeSection id="topics" title={m.help_topics_title()}>
			<HelpTopicIndex topics={data.topics} />
		</HelpHomeSection>
		<HelpFurtherHelp {feedback} />
	</div>
</HelpPage>

<style>
	.help-home {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-8);
	}

	.welcome {
		display: grid;
		justify-items: center;
		gap: var(--space-2);
		padding-block-start: var(--space-5);
		text-align: center;
	}

	h1 {
		font-size: var(--font-size-page-title);
		letter-spacing: var(--letter-spacing-tight);
		overflow-wrap: anywhere;
	}

	.welcome > p {
		max-inline-size: var(--measure-reading);
		color: var(--color-text-muted);
		font-size: var(--font-size-md);
	}

	.search {
		inline-size: min(100%, 44rem);
		margin-block: var(--space-4) var(--space-3);
		text-align: start;
	}

	@container help-page (width < 40rem) {
		.help-home {
			gap: var(--space-7);
		}

		.welcome {
			justify-items: stretch;
			padding-block-start: var(--space-3);
			text-align: start;
		}

		.welcome > p {
			font-size: var(--font-size-sm);
		}
	}

	@media (width < 48rem) {
		h1 {
			font-size: var(--font-size-2xl);
		}
	}
</style>
