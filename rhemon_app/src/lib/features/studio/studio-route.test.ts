// SPDX-License-Identifier: AGPL-3.0-only

import { describe, expect, it } from 'vitest';
import { findSimpleEditorPath, isEditorPath, isStudioPath, toEditPath } from './studio-route.ts';

describe('isEditorPath', () => {
	it.each(['/studio', '/studio/x', '/edit', '/edit/', '/edit/drafts/new', '/%65dit/x'])(
		'covers %s',
		(pathname) => {
			expect(isEditorPath(pathname)).toBe(true);
		}
	);

	it.each(['/', '/editor', '/edited/x', '/articles/edit', '/edit%2Fx'])(
		'leaves %s alone',
		(pathname) => {
			expect(isEditorPath(pathname)).toBe(false);
		}
	);

	it('keeps both editors apart', () => {
		expect(isStudioPath('/edit/x')).toBe(false);
	});
});

describe('toEditPath', () => {
	it('names the same document in the other editor', () => {
		expect(toEditPath('/studio/drafts/new?id=1&source=2')).toBe('/edit/drafts/new?id=1&source=2');
	});
});

describe('findSimpleEditorPath', () => {
	it('opens the same document in the Simple editor', () => {
		expect(findSimpleEditorPath('/studio/drafts/new', '?id=1')).toBe('/edit/drafts/new?id=1');
		expect(findSimpleEditorPath('/studio/article-1', '')).toBe('/edit/article-1');
		expect(findSimpleEditorPath('/studio', '')).toBe('/edit');
	});

	it('offers nothing for the profile page or other pages', () => {
		expect(findSimpleEditorPath('/studio/drafts/profile', '')).toBeUndefined();
		expect(findSimpleEditorPath('/articles/granite', '')).toBeUndefined();
	});
});
