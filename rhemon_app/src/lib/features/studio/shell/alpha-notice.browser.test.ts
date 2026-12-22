// SPDX-License-Identifier: AGPL-3.0-only

import { mount, unmount } from 'svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import AlphaNotice from './AlphaNotice.svelte';

let mounted: Record<string, unknown> | undefined;

afterEach(async () => {
	if (mounted) await unmount(mounted);
	mounted = undefined;
	sessionStorage.clear();
});

describe('AlphaNotice', () => {
	it('warns about large documents only above the threshold', async () => {
		mounted = mount(AlphaNotice, { target: document.body, props: { elementCount: 1_500 } });
		await expect.element(page.getByText('Public alpha.')).toBeVisible();
		expect(page.getByText(/Editing can become slow/).elements()).toHaveLength(0);
		await unmount(mounted);

		mounted = mount(AlphaNotice, { target: document.body, props: { elementCount: 1_501 } });
		await expect.element(page.getByText(/This document has 1,501 elements/)).toBeVisible();
	});

	it('hides the alpha notice for the session but keeps the large document warning', async () => {
		mounted = mount(AlphaNotice, { target: document.body, props: { elementCount: 1_501 } });
		await page.getByRole('button', { name: 'Hide for this session' }).click();
		expect(page.getByText('Public alpha.').elements()).toHaveLength(0);
		await expect.element(page.getByText(/This document has 1,501 elements/)).toBeVisible();
		await unmount(mounted);

		mounted = mount(AlphaNotice, { target: document.body, props: { elementCount: 10 } });
		expect(page.getByText('Public alpha.').elements()).toHaveLength(0);
		sessionStorage.clear();
		await unmount(mounted);

		mounted = mount(AlphaNotice, { target: document.body, props: { elementCount: 10 } });
		await expect.element(page.getByText('Public alpha.')).toBeVisible();
	});
});
