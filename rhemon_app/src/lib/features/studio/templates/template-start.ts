// SPDX-License-Identifier: AGPL-3.0-only

import { CONTENT_LANGUAGES } from '#lib/features/documents/content-languages.ts';
import type { ArticleDocument, NodeId } from '#lib/features/documents/types.ts';
import { instantiateTemplate } from './instantiate.ts';
import {
	findArticleTemplate,
	selectTemplateEdition,
	type TemplateHint,
	type TemplateKey
} from './registry.ts';

const TEMPLATE_PARAMETER = 'template';
const LANGUAGE_PARAMETER = 'language';

export interface TemplateStart {
	readonly document: ArticleDocument;
	readonly hints: ReadonlyMap<NodeId, TemplateHint>;
	readonly language: string;
}

export function describeTemplateQuery(key: TemplateKey, language: string): string {
	return new URLSearchParams({
		[TEMPLATE_PARAMETER]: key,
		[LANGUAGE_PARAMETER]: language
	}).toString();
}

export function readTemplateStart(
	query: URLSearchParams,
	createId: () => NodeId
): TemplateStart | undefined {
	const template = findArticleTemplate(query.get(TEMPLATE_PARAMETER) ?? '');
	const language = query.get(LANGUAGE_PARAMETER);
	if (!template || language === null || !CONTENT_LANGUAGES.includes(language)) return undefined;
	return { ...instantiateTemplate(selectTemplateEdition(template, language), createId), language };
}
