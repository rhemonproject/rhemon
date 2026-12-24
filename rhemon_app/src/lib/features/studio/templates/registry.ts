// SPDX-License-Identifier: AGPL-3.0-only

import { m } from '#lib/paraglide/messages.js';
import type { ArticleDocument, NodeId } from '#lib/features/documents/types.ts';
import biographyDe from './biography.de.json';
import biographyEn from './biography.en.json';
import blankDe from './blank.de.json';
import blankEn from './blank.en.json';
import classicDe from './classic.de.json';
import classicEn from './classic.en.json';
import geographyDe from './geography.de.json';
import geographyEn from './geography.en.json';
import historyDe from './history.de.json';
import historyEn from './history.en.json';
import scienceDe from './science.de.json';
import scienceEn from './science.en.json';
import visualDe from './visual.de.json';
import visualEn from './visual.en.json';

export type TemplateKey =
	'blank' | 'classic' | 'biography' | 'geography' | 'science' | 'history' | 'visual';

export const TEMPLATE_LANGUAGES = ['en', 'de'] as const;

export type TemplateLanguage = (typeof TEMPLATE_LANGUAGES)[number];

export type TemplateHint = () => string;

export type TemplateHints = Readonly<Record<NodeId, TemplateHint>>;

export interface ArticleTemplate {
	readonly key: TemplateKey;
	readonly label: () => string;
	readonly description: () => string;
	readonly documents: Readonly<Record<TemplateLanguage, ArticleDocument>>;
	readonly hints: TemplateHints;
}

export interface TemplateEdition {
	readonly template: ArticleTemplate;
	readonly language: TemplateLanguage;
	readonly document: ArticleDocument;
	readonly hints: TemplateHints;
	readonly translateHeadings: boolean;
}

const FALLBACK_LANGUAGE: TemplateLanguage = 'en';

function documents(en: unknown, de: unknown): Record<TemplateLanguage, ArticleDocument> {
	return { en: en as ArticleDocument, de: de as ArticleDocument };
}

export const ARTICLE_TEMPLATES: readonly ArticleTemplate[] = [
	{
		key: 'blank',
		label: m.studio_template_blank_label,
		description: m.studio_template_blank_description,
		documents: documents(blankEn, blankDe),
		hints: {
			'01950000-0000-7000-8000-010000000002': m.studio_template_hint_title,
			'01950000-0000-7000-8000-010000000004': m.studio_template_hint_introduction
		}
	},
	{
		key: 'classic',
		label: m.studio_template_classic_label,
		description: m.studio_template_classic_description,
		documents: documents(classicEn, classicDe),
		hints: {
			'01950000-0000-7000-8000-020000000002': m.studio_template_hint_title,
			'01950000-0000-7000-8000-020000000004': m.studio_template_hint_introduction,
			'01950000-0000-7000-8000-020000000007': m.studio_template_hint_classic_overview,
			'01950000-0000-7000-8000-02000000000b': m.studio_template_hint_classic_history,
			'01950000-0000-7000-8000-02000000000f': m.studio_template_hint_classic_characteristics,
			'01950000-0000-7000-8000-020000000013': m.studio_template_hint_classic_reception
		}
	},
	{
		key: 'biography',
		label: m.studio_template_biography_label,
		description: m.studio_template_biography_description,
		documents: documents(biographyEn, biographyDe),
		hints: {
			'01950000-0000-7000-8000-030000000002': m.studio_template_hint_title,
			'01950000-0000-7000-8000-030000000009': m.studio_template_hint_introduction,
			'01950000-0000-7000-8000-03000000000c': m.studio_template_hint_biography_life,
			'01950000-0000-7000-8000-030000000010': m.studio_template_hint_biography_work,
			'01950000-0000-7000-8000-030000000014': m.studio_template_hint_biography_legacy,
			'01950000-0000-7000-8000-030000000018': m.studio_template_hint_biography_honours
		}
	},
	{
		key: 'geography',
		label: m.studio_template_geography_label,
		description: m.studio_template_geography_description,
		documents: documents(geographyEn, geographyDe),
		hints: {
			'01950000-0000-7000-8000-040000000002': m.studio_template_hint_title,
			'01950000-0000-7000-8000-040000000009': m.studio_template_hint_introduction,
			'01950000-0000-7000-8000-04000000000c': m.studio_template_hint_geography_location,
			'01950000-0000-7000-8000-040000000010': m.studio_template_hint_geography_history,
			'01950000-0000-7000-8000-040000000014': m.studio_template_hint_geography_population,
			'01950000-0000-7000-8000-040000000018': m.studio_template_hint_geography_economy,
			'01950000-0000-7000-8000-04000000001c': m.studio_template_hint_geography_culture
		}
	},
	{
		key: 'science',
		label: m.studio_template_science_label,
		description: m.studio_template_science_description,
		documents: documents(scienceEn, scienceDe),
		hints: {
			'01950000-0000-7000-8000-050000000002': m.studio_template_hint_title,
			'01950000-0000-7000-8000-050000000004': m.studio_template_hint_introduction,
			'01950000-0000-7000-8000-050000000007': m.studio_template_hint_science_definition,
			'01950000-0000-7000-8000-05000000000b': m.studio_template_hint_science_foundations,
			'01950000-0000-7000-8000-050000000010': m.studio_template_hint_science_applications,
			'01950000-0000-7000-8000-050000000014': m.studio_template_hint_science_research_history,
			'01950000-0000-7000-8000-050000000018': m.studio_template_hint_science_open_questions
		}
	},
	{
		key: 'history',
		label: m.studio_template_history_label,
		description: m.studio_template_history_description,
		documents: documents(historyEn, historyDe),
		hints: {
			'01950000-0000-7000-8000-060000000002': m.studio_template_hint_title,
			'01950000-0000-7000-8000-060000000008': m.studio_template_hint_introduction,
			'01950000-0000-7000-8000-06000000000b': m.studio_template_hint_history_background,
			'01950000-0000-7000-8000-06000000000f': m.studio_template_hint_history_course,
			'01950000-0000-7000-8000-060000000013': m.studio_template_hint_history_consequences,
			'01950000-0000-7000-8000-060000000017': m.studio_template_hint_history_reception,
			'01950000-0000-7000-8000-06000000001b': m.studio_template_hint_history_timeline
		}
	},
	{
		key: 'visual',
		label: m.studio_template_visual_label,
		description: m.studio_template_visual_description,
		documents: documents(visualEn, visualDe),
		hints: {
			'01950000-0000-7000-8000-070000000002': m.studio_template_hint_title,
			'01950000-0000-7000-8000-070000000004': m.studio_template_hint_introduction,
			'01950000-0000-7000-8000-070000000007': m.studio_template_hint_visual_introduction,
			'01950000-0000-7000-8000-07000000000b': m.studio_template_hint_visual_step_one,
			'01950000-0000-7000-8000-07000000000c': m.studio_template_hint_visual_figure,
			'01950000-0000-7000-8000-070000000010': m.studio_template_hint_visual_step_two,
			'01950000-0000-7000-8000-070000000011': m.studio_template_hint_visual_figure,
			'01950000-0000-7000-8000-070000000015': m.studio_template_hint_visual_step_three,
			'01950000-0000-7000-8000-070000000016': m.studio_template_hint_visual_figure,
			'01950000-0000-7000-8000-07000000001a': m.studio_template_hint_visual_summary
		}
	}
];

function findTemplateLanguage(contentLanguage: string): TemplateLanguage | undefined {
	const primary = contentLanguage.split('-')[0].toLowerCase();
	return TEMPLATE_LANGUAGES.find((language) => language === primary);
}

function hasHeadingText(document: ArticleDocument): boolean {
	return Object.values(document.nodes).some(
		(node) => node.type === 'heading' && Array.isArray(node.content) && node.content.length > 0
	);
}

export function selectTemplateEdition(
	template: ArticleTemplate,
	contentLanguage: string
): TemplateEdition {
	const matching = findTemplateLanguage(contentLanguage);
	const language = matching ?? FALLBACK_LANGUAGE;
	const document = template.documents[language];
	return {
		template,
		language,
		document,
		hints: template.hints,
		translateHeadings: matching === undefined && hasHeadingText(document)
	};
}
