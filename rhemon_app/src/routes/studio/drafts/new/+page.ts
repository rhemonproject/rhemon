// SPDX-License-Identifier: AGPL-3.0-only

import { redirect } from '@sveltejs/kit';
import { resolve } from '$app/paths';
import { isUuid } from '#lib/features/articles/api.ts';
import { generateUuidV7 } from '#lib/features/documents/ids.ts';
import { readTemplateStart } from '#lib/features/studio/templates/template-start.ts';
import { loadNewTranslation } from '#lib/features/studio/translations/new-translation.ts';
import type { PageLoadEvent } from './$types';

export async function load({ url, fetch, parent }: PageLoadEvent) {
	await parent();
	const id = url.searchParams.get('id');
	if (id === null || !isUuid(id)) {
		const query = new URLSearchParams(url.searchParams);
		query.set('id', generateUuidV7());
		redirect(307, `${resolve('/studio/drafts/new')}?${query.toString()}`);
	}
	const translation = await loadNewTranslation(fetch, url.searchParams);
	const template = translation ? undefined : readTemplateStart(url.searchParams, generateUuidV7);
	return { id, translation, template };
}
