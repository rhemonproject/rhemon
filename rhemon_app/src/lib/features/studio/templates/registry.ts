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

const TEMPLATE_HINT_MESSAGES = {
	biography_born: m.studio_template_hint_biography_born,
	biography_died: m.studio_template_hint_biography_died,
	biography_honours: m.studio_template_hint_biography_honours,
	biography_known_for: m.studio_template_hint_biography_known_for,
	biography_legacy: m.studio_template_hint_biography_legacy,
	biography_life: m.studio_template_hint_biography_life,
	biography_occupation: m.studio_template_hint_biography_occupation,
	biography_work: m.studio_template_hint_biography_work,
	classic_characteristics: m.studio_template_hint_classic_characteristics,
	classic_history: m.studio_template_hint_classic_history,
	classic_overview: m.studio_template_hint_classic_overview,
	classic_reception: m.studio_template_hint_classic_reception,
	geography_area: m.studio_template_hint_geography_area,
	geography_coordinates: m.studio_template_hint_geography_coordinates,
	geography_country: m.studio_template_hint_geography_country,
	geography_culture: m.studio_template_hint_geography_culture,
	geography_economy: m.studio_template_hint_geography_economy,
	geography_history: m.studio_template_hint_geography_history,
	geography_inhabitants: m.studio_template_hint_geography_inhabitants,
	geography_location: m.studio_template_hint_geography_location,
	geography_population: m.studio_template_hint_geography_population,
	history_background: m.studio_template_hint_history_background,
	history_consequences: m.studio_template_hint_history_consequences,
	history_course: m.studio_template_hint_history_course,
	history_participants: m.studio_template_hint_history_participants,
	history_period: m.studio_template_hint_history_period,
	history_place: m.studio_template_hint_history_place,
	history_reception: m.studio_template_hint_history_reception,
	history_timeline: m.studio_template_hint_history_timeline,
	introduction: m.studio_template_hint_introduction,
	science_applications: m.studio_template_hint_science_applications,
	science_definition: m.studio_template_hint_science_definition,
	science_foundations: m.studio_template_hint_science_foundations,
	science_open_questions: m.studio_template_hint_science_open_questions,
	science_research_history: m.studio_template_hint_science_research_history,
	title: m.studio_template_hint_title,
	visual_figure: m.studio_template_hint_visual_figure,
	visual_introduction: m.studio_template_hint_visual_introduction,
	visual_step_one: m.studio_template_hint_visual_step_one,
	visual_step_three: m.studio_template_hint_visual_step_three,
	visual_step_two: m.studio_template_hint_visual_step_two,
	visual_summary: m.studio_template_hint_visual_summary
} as const satisfies Readonly<Record<string, () => string>>;

export type TemplateKey =
	'blank' | 'classic' | 'biography' | 'geography' | 'science' | 'history' | 'visual';

export const TEMPLATE_LANGUAGES = ['en', 'de'] as const;

export type TemplateLanguage = (typeof TEMPLATE_LANGUAGES)[number];

export type TemplateHint = keyof typeof TEMPLATE_HINT_MESSAGES;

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
			'01950000-0000-7000-8000-010000000002': 'title',
			'01950000-0000-7000-8000-010000000004': 'introduction'
		}
	},
	{
		key: 'classic',
		label: m.studio_template_classic_label,
		description: m.studio_template_classic_description,
		documents: documents(classicEn, classicDe),
		hints: {
			'01950000-0000-7000-8000-020000000002': 'title',
			'01950000-0000-7000-8000-020000000004': 'introduction',
			'01950000-0000-7000-8000-020000000007': 'classic_overview',
			'01950000-0000-7000-8000-02000000000b': 'classic_history',
			'01950000-0000-7000-8000-02000000000f': 'classic_characteristics',
			'01950000-0000-7000-8000-020000000013': 'classic_reception'
		}
	},
	{
		key: 'biography',
		label: m.studio_template_biography_label,
		description: m.studio_template_biography_description,
		documents: documents(biographyEn, biographyDe),
		hints: {
			'01950000-0000-7000-8000-030000000002': 'title',
			'01950000-0000-7000-8000-030000000004': 'biography_born',
			'01950000-0000-7000-8000-030000000005': 'biography_died',
			'01950000-0000-7000-8000-030000000006': 'biography_occupation',
			'01950000-0000-7000-8000-030000000007': 'biography_known_for',
			'01950000-0000-7000-8000-030000000009': 'introduction',
			'01950000-0000-7000-8000-03000000000c': 'biography_life',
			'01950000-0000-7000-8000-030000000010': 'biography_work',
			'01950000-0000-7000-8000-030000000014': 'biography_legacy',
			'01950000-0000-7000-8000-030000000018': 'biography_honours'
		}
	},
	{
		key: 'geography',
		label: m.studio_template_geography_label,
		description: m.studio_template_geography_description,
		documents: documents(geographyEn, geographyDe),
		hints: {
			'01950000-0000-7000-8000-040000000002': 'title',
			'01950000-0000-7000-8000-040000000004': 'geography_country',
			'01950000-0000-7000-8000-040000000005': 'geography_area',
			'01950000-0000-7000-8000-040000000006': 'geography_inhabitants',
			'01950000-0000-7000-8000-040000000007': 'geography_coordinates',
			'01950000-0000-7000-8000-040000000009': 'introduction',
			'01950000-0000-7000-8000-04000000000c': 'geography_location',
			'01950000-0000-7000-8000-040000000010': 'geography_history',
			'01950000-0000-7000-8000-040000000014': 'geography_population',
			'01950000-0000-7000-8000-040000000018': 'geography_economy',
			'01950000-0000-7000-8000-04000000001c': 'geography_culture'
		}
	},
	{
		key: 'science',
		label: m.studio_template_science_label,
		description: m.studio_template_science_description,
		documents: documents(scienceEn, scienceDe),
		hints: {
			'01950000-0000-7000-8000-050000000002': 'title',
			'01950000-0000-7000-8000-050000000004': 'introduction',
			'01950000-0000-7000-8000-050000000007': 'science_definition',
			'01950000-0000-7000-8000-05000000000b': 'science_foundations',
			'01950000-0000-7000-8000-050000000010': 'science_applications',
			'01950000-0000-7000-8000-050000000014': 'science_research_history',
			'01950000-0000-7000-8000-050000000018': 'science_open_questions'
		}
	},
	{
		key: 'history',
		label: m.studio_template_history_label,
		description: m.studio_template_history_description,
		documents: documents(historyEn, historyDe),
		hints: {
			'01950000-0000-7000-8000-060000000002': 'title',
			'01950000-0000-7000-8000-060000000004': 'history_period',
			'01950000-0000-7000-8000-060000000005': 'history_place',
			'01950000-0000-7000-8000-060000000006': 'history_participants',
			'01950000-0000-7000-8000-060000000008': 'introduction',
			'01950000-0000-7000-8000-06000000000b': 'history_background',
			'01950000-0000-7000-8000-06000000000f': 'history_course',
			'01950000-0000-7000-8000-060000000013': 'history_consequences',
			'01950000-0000-7000-8000-060000000017': 'history_reception',
			'01950000-0000-7000-8000-06000000001b': 'history_timeline'
		}
	},
	{
		key: 'visual',
		label: m.studio_template_visual_label,
		description: m.studio_template_visual_description,
		documents: documents(visualEn, visualDe),
		hints: {
			'01950000-0000-7000-8000-070000000002': 'title',
			'01950000-0000-7000-8000-070000000004': 'introduction',
			'01950000-0000-7000-8000-070000000007': 'visual_introduction',
			'01950000-0000-7000-8000-07000000000b': 'visual_step_one',
			'01950000-0000-7000-8000-07000000000c': 'visual_figure',
			'01950000-0000-7000-8000-070000000010': 'visual_step_two',
			'01950000-0000-7000-8000-070000000011': 'visual_figure',
			'01950000-0000-7000-8000-070000000015': 'visual_step_three',
			'01950000-0000-7000-8000-070000000016': 'visual_figure',
			'01950000-0000-7000-8000-07000000001a': 'visual_summary'
		}
	}
];

export function describeTemplateHint(hint: TemplateHint): string {
	return TEMPLATE_HINT_MESSAGES[hint]();
}

export function isTemplateHint(value: unknown): value is TemplateHint {
	return typeof value === 'string' && Object.hasOwn(TEMPLATE_HINT_MESSAGES, value);
}

export function findArticleTemplate(key: string): ArticleTemplate | undefined {
	return ARTICLE_TEMPLATES.find((template) => template.key === key);
}

function findTemplateLanguage(contentLanguage: string): TemplateLanguage | undefined {
	const primary = contentLanguage.split('-')[0].toLowerCase();
	return TEMPLATE_LANGUAGES.find((language) => language === primary);
}

export function hasTemplateEdition(contentLanguage: string): boolean {
	return findTemplateLanguage(contentLanguage) !== undefined;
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
