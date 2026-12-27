<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import type { Change } from '#lib/features/changes/api.ts';
	import ProfileLink from '#lib/features/profiles/ProfileLink.svelte';
	import InlineMessage from '#lib/i18n/InlineMessage.svelte';
	import { m } from '#lib/paraglide/messages.js';

	interface Props {
		actor: Change['actor'];
	}

	let { actor }: Props = $props();
</script>

{#if actor}
	<InlineMessage message={(author: string) => m.home_change_by({ author })}>
		<ProfileLink username={actor.username} kind={actor.kind} />
	</InlineMessage>
{:else}
	{m.changes_unknown_account()}
{/if}
