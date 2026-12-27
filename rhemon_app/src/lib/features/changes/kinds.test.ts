// SPDX-License-Identifier: AGPL-3.0-only

import { describe, expect, it } from 'vitest';
import { CHANGE_KINDS, readChangeKindTone } from './kinds.ts';

describe('readChangeKindTone', () => {
	it('groups every change kind into a tone', () => {
		expect(
			Object.fromEntries(CHANGE_KINDS.map((kind) => [kind, readChangeKindTone(kind)]))
		).toEqual({
			created: 'created',
			edited: 'edited',
			restored: 'restored',
			reverted: 'restored',
			translated: 'translation',
			language_changed: 'metadata',
			address_changed: 'metadata',
			text_kind_changed: 'metadata',
			translation_linked: 'translation',
			translation_unlinked: 'translation'
		});
	});

	it('shows unknown kinds like metadata', () => {
		expect(readChangeKindTone('merged')).toBe('metadata');
	});
});
