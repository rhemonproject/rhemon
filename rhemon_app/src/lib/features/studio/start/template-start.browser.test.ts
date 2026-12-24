// SPDX-License-Identifier: AGPL-3.0-only

import { mount, unmount, type Component, type ComponentProps } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { AccountSession, setAccountSession } from '#lib/features/auth/account-session.svelte.ts';
import { createUuidV7Generator } from '#lib/features/documents/ids.ts';
import { EditorHarness } from '#lib/features/simple-editor/testing.ts';
import { closePage, query } from '#lib/testing/page-harness.ts';
import { ADA, FakeDraftServer, FakeLocalDrafts } from '../drafts/fake-services.ts';
import StudioStart from '../StudioStart.svelte';
import { readTemplateStart } from '../templates/template-start.ts';

vi.mock('$app/state', () => import('#lib/testing/page-state.ts'));
vi.mock('$app/navigation', () => ({
	goto: vi.fn(() => Promise.resolve()),
	afterNavigate: () => {},
	beforeNavigate: () => {},
	onNavigate: () => {}
}));

afterEach(closePage);

const LIFE_HINT = 'Where and when did the person live? Which stations shaped them?';

const StartWithAccount: Component<ComponentProps<typeof StudioStart>> = (internals, props) => {
	const account = new AccountSession();
	account.signedIn(ADA);
	setAccountSession(account);
	return StudioStart(internals, props);
};

function followNextLink(): Promise<URL> {
	return new Promise((resolve) => {
		document.addEventListener(
			'click',
			(event) => {
				event.preventDefault();
				const link = event.target instanceof Element ? event.target.closest('a') : null;
				resolve(new URL(link?.href ?? location.href));
			},
			{ capture: true, once: true }
		);
	});
}

it('starts a template from the keyboard and shows its hints while writing', async () => {
	const start = mount(StartWithAccount, {
		target: document.body,
		props: {
			api: new FakeDraftServer(),
			local: new FakeLocalDrafts(),
			loadPublished: () => Promise.resolve({ ok: true, value: { nextCursor: null, changes: [] } })
		}
	});
	const templates = page.getByRole('list', { name: 'Templates' });
	const blank = templates.getByRole('link', { name: /^Blank/ });
	await expect.element(blank).toHaveAttribute('tabindex', '0');

	blank.element().focus();
	await userEvent.keyboard('{ArrowRight}{ArrowRight}');
	const biography = templates.getByRole('link', { name: /^Biography/ });
	await expect.element(biography).toHaveFocus();
	const followed = followNextLink();
	await userEvent.keyboard('{Enter}');
	const url = await followed;

	expect(url.pathname).toBe('/studio/drafts/new');
	const template = readTemplateStart(url.searchParams, createUuidV7Generator());
	expect(template?.language).toBe('en');
	await unmount(start);
	await new EditorHarness().open({ kind: 'new', id: 'new-template', template });

	const life = await vi.waitFor(() => query(`[role="textbox"][aria-placeholder="${LIFE_HINT}"]`));
	await expect.element(page.elementLocator(life)).toBeVisible();
	expect(getComputedStyle(life, '::before').content).toBe(`"${LIFE_HINT}"`);
});
