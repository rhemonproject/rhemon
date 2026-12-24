// SPDX-License-Identifier: AGPL-3.0-only

import { describe, expect, it } from 'vitest';
import { createUuidV7Generator } from '#lib/features/documents/ids.ts';
import type { ArticleDocument, NodeId } from '#lib/features/documents/types.ts';
import { instantiateTemplate } from './instantiate.ts';
import {
	ARTICLE_TEMPLATES,
	describeTemplateHint,
	selectTemplateEdition,
	TEMPLATE_LANGUAGES,
	type ArticleTemplate
} from './registry.ts';

const UUID = /[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/g;
const TEXT_FIELDS: ReadonlySet<string> = new Set(['text', 'name']);

const EDITIONS = ARTICLE_TEMPLATES.flatMap((template) =>
	TEMPLATE_LANGUAGES.map((language) => ({ template, language }))
);

function collectUuids(document: ArticleDocument): Set<string> {
	return new Set(JSON.stringify(document).match(UUID));
}

function listShared(first: Set<string>, second: Set<string>): string[] {
	return [...first].filter((id) => second.has(id));
}

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function describeStructure(document: ArticleDocument, withoutText = false) {
	const ordinals = new Map<string, number>();
	const rename = (id: string) => {
		if (!ordinals.has(id)) ordinals.set(id, ordinals.size);
		return `#${ordinals.get(id)}`;
	};
	const replace = (value: unknown, field = ''): unknown => {
		if (typeof value === 'string') {
			if (withoutText && TEXT_FIELDS.has(field)) return '';
			return value.replace(UUID, rename);
		}
		if (Array.isArray(value)) return value.map((entry) => replace(entry));
		if (!isRecord(value)) return value;
		return Object.fromEntries(
			Object.entries(value).map(([key, entry]) => [key, replace(entry, key)])
		);
	};
	let visited = 0;
	const visit = (id: NodeId): unknown => {
		visited += 1;
		const { children, ...fields } = document.nodes[id];
		return {
			id: rename(id),
			fields: replace(fields),
			children: Array.isArray(children) ? children.map((child: NodeId) => visit(child)) : undefined
		};
	};
	const { nodes, root, ...rest } = document;
	const tree = visit(root);
	return { rest: replace(rest), tree, reachable: visited === Object.keys(nodes).length };
}

function listHintTargets(document: ArticleDocument): Set<string> {
	const targets = new Set(Object.keys(document.nodes));
	const collect = (value: unknown) => {
		if (Array.isArray(value)) value.forEach(collect);
		else if (isRecord(value)) {
			for (const [key, entry] of Object.entries(value)) {
				if (key === 'id' && typeof entry === 'string') targets.add(entry);
				else collect(entry);
			}
		}
	};
	collect(document.nodes);
	return targets;
}

function findTemplate(key: string): ArticleTemplate {
	const template = ARTICLE_TEMPLATES.find((candidate) => candidate.key === key);
	if (!template) throw new Error(`missing template ${key}`);
	return template;
}

describe('article templates', () => {
	it('offers seven templates with blank first', () => {
		const keys = ARTICLE_TEMPLATES.map(({ key }) => key);

		expect(keys).toEqual([
			'blank',
			'classic',
			'biography',
			'geography',
			'science',
			'history',
			'visual'
		]);
		for (const template of ARTICLE_TEMPLATES) {
			expect(template.label()).not.toBe('');
			expect(template.description()).not.toBe('');
		}
	});

	it.each(ARTICLE_TEMPLATES)('keeps both editions of $key structurally identical', (template) => {
		const [first, ...others] = TEMPLATE_LANGUAGES.map((language) =>
			describeStructure(template.documents[language], true)
		);

		expect(first.reachable).toBe(true);
		for (const other of others) expect(other).toEqual(first);
	});

	it.each(EDITIONS)('places every hint of $template.key in the $language edition', (edition) => {
		const document = edition.template.documents[edition.language];
		const targets = listHintTargets(document);

		for (const id of Object.keys(edition.template.hints)) expect(targets).toContain(id);
	});

	it.each(EDITIONS)('instantiates $template.key ($language) with fresh ids', (edition) => {
		const { document, hints } = selectTemplateEdition(edition.template, edition.language);
		const createId = createUuidV7Generator();

		const first = instantiateTemplate({ document, hints }, createId);
		const second = instantiateTemplate({ document, hints }, createId);

		const templateIds = collectUuids(document);
		const firstIds = collectUuids(first.document);
		const secondIds = collectUuids(second.document);
		expect(firstIds.size).toBe(templateIds.size);
		expect(secondIds.size).toBe(templateIds.size);
		expect(listShared(firstIds, secondIds)).toEqual([]);
		expect(listShared(firstIds, templateIds)).toEqual([]);
		expect(listShared(secondIds, templateIds)).toEqual([]);
	});

	it.each(EDITIONS)('copies $template.key ($language) unchanged up to ids', (edition) => {
		const { document, hints } = selectTemplateEdition(edition.template, edition.language);
		const original = structuredClone(document);

		const instance = instantiateTemplate({ document, hints }, createUuidV7Generator());

		expect(describeStructure(instance.document)).toEqual(describeStructure(document));
		expect(document).toEqual(original);
	});

	it.each(EDITIONS)('moves the hints of $template.key ($language) to the new ids', (edition) => {
		const { document, hints } = selectTemplateEdition(edition.template, edition.language);

		const instance = instantiateTemplate({ document, hints }, createUuidV7Generator());

		const targets = listHintTargets(instance.document);
		const serialized = JSON.stringify(instance.document);
		expect(instance.hints.size).toBe(Object.keys(hints).length);
		for (const [id, hint] of instance.hints) {
			expect(targets).toContain(id);
			expect(serialized).not.toContain(describeTemplateHint(hint));
		}
		expect([...instance.hints.values()]).toEqual(Object.values(hints));
	});

	it('selects the edition that matches the content language', () => {
		const classic = findTemplate('classic');

		expect(selectTemplateEdition(classic, 'de')).toMatchObject({
			language: 'de',
			document: classic.documents.de,
			translateHeadings: false
		});
		expect(selectTemplateEdition(classic, 'de-CH').language).toBe('de');
		expect(selectTemplateEdition(classic, 'en-GB')).toMatchObject({
			language: 'en',
			translateHeadings: false
		});
	});

	it('falls back to English and asks for translated headings', () => {
		const classic = findTemplate('classic');

		expect(selectTemplateEdition(classic, 'fr')).toMatchObject({
			language: 'en',
			document: classic.documents.en,
			translateHeadings: true
		});
		expect(selectTemplateEdition(classic, 'dsb').translateHeadings).toBe(true);
		expect(selectTemplateEdition(findTemplate('blank'), 'fr')).toMatchObject({
			language: 'en',
			translateHeadings: false
		});
	});
});
