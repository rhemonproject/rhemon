// SPDX-License-Identifier: AGPL-3.0-only

import { describe, expect, it, vi } from 'vitest';
import { TEMPLATE_HINTS_KEY } from './hint-storage.ts';
import type { TemplateHint } from './registry.ts';
import { keepTemplateHints, TemplateHints } from './template-hints.ts';

class MemoryStorage implements Storage {
	readonly #items = new Map<string, string>();

	get length() {
		return this.#items.size;
	}

	clear() {
		this.#items.clear();
	}

	getItem(key: string) {
		return this.#items.get(key) ?? null;
	}

	key(index: number) {
		return [...this.#items.keys()][index] ?? null;
	}

	removeItem(key: string) {
		this.#items.delete(key);
	}

	setItem(key: string, value: string) {
		this.#items.set(key, value);
	}
}

const CREATED = new Map<string, TemplateHint>([
	['title-id', 'title'],
	['life-id', 'biography_life']
]);

function readStored(storage: Storage): unknown {
	return JSON.parse(storage.getItem(TEMPLATE_HINTS_KEY) ?? 'null');
}

describe('template hints', () => {
	it('keeps the hints of a new draft for later sessions', () => {
		const storage = new MemoryStorage();
		const created = new TemplateHints({
			accountId: 'ada',
			draftId: 'new-1',
			created: CREATED,
			storage: () => storage
		});

		const reopened = new TemplateHints({
			accountId: 'ada',
			draftId: 'new-1',
			storage: () => storage
		});

		expect(created.describe('life-id')).toBe(
			'Where and when did the person live? Which stations shaped them?'
		);
		expect(reopened.hints).toEqual(CREATED);
		expect(reopened.describe('title-id')).toBe('Name of the subject');
		expect(reopened.describe('unknown-id')).toBeUndefined();
	});

	it('moves the hints to the draft id once the draft is saved', () => {
		const storage = new MemoryStorage();
		const session = new TemplateHints({
			accountId: 'ada',
			draftId: 'new-1',
			created: CREATED,
			storage: () => storage
		});

		session.bind('draft-1');

		expect(readStored(storage)).toEqual({
			ada: { 'draft-1': { 'title-id': 'title', 'life-id': 'biography_life' } }
		});
		expect(
			new TemplateHints({ accountId: 'ada', draftId: 'draft-1', storage: () => storage }).hints
		).toEqual(CREATED);
	});

	it('drops the hints of drafts that are gone and ignores what it cannot read', () => {
		const storage = new MemoryStorage();
		storage.setItem(
			TEMPLATE_HINTS_KEY,
			JSON.stringify({
				ada: {
					kept: { a: 'title', b: 'no_such_hint', c: 7 },
					published: { a: 'introduction' },
					broken: 'title'
				},
				grace: { other: { a: 'title' } }
			})
		);

		keepTemplateHints('ada', ['kept', 'broken'], () => storage);

		expect(readStored(storage)).toEqual({
			ada: { kept: { a: 'title' } },
			grace: { other: { a: 'title' } }
		});
		expect(
			new TemplateHints({ accountId: 'ada', draftId: 'kept', storage: () => storage }).hints
		).toEqual(new Map([['a', 'title']]));
		storage.setItem(TEMPLATE_HINTS_KEY, '{');
		expect(
			new TemplateHints({ accountId: 'ada', draftId: 'kept', storage: () => storage }).hints.size
		).toBe(0);
	});

	it('keeps the hints of each account apart', () => {
		const storage = new MemoryStorage();
		new TemplateHints({
			accountId: 'ada',
			draftId: 'new-1',
			created: CREATED,
			storage: () => storage
		});

		keepTemplateHints('grace', [], () => storage);

		expect(
			new TemplateHints({ accountId: 'grace', draftId: 'new-1', storage: () => storage }).hints.size
		).toBe(0);
		expect(
			new TemplateHints({ accountId: 'ada', draftId: 'new-1', storage: () => storage }).hints
		).toEqual(CREATED);
	});

	it('drops hints stored without an account', () => {
		const storage = new MemoryStorage();
		storage.setItem(TEMPLATE_HINTS_KEY, JSON.stringify({ 'draft-1': { a: 'title' } }));

		expect(
			new TemplateHints({ accountId: 'ada', draftId: 'draft-1', storage: () => storage }).hints.size
		).toBe(0);
	});

	it('keeps the hints in memory when the browser refuses to store them', () => {
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => undefined);
		const refusing = () => {
			throw new DOMException('Storage is disabled.', 'SecurityError');
		};

		const session = new TemplateHints({
			accountId: 'ada',
			draftId: 'new-1',
			created: CREATED,
			storage: refusing
		});
		session.bind('draft-1');

		expect(session.describe('title-id')).toBe('Name of the subject');
		expect(warn).toHaveBeenCalledTimes(2);
		warn.mockRestore();
	});
});
