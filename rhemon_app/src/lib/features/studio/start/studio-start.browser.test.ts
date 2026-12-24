// SPDX-License-Identifier: AGPL-3.0-only

import { mount, unmount, type Component, type ComponentProps } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { AccountSession, setAccountSession } from '#lib/features/auth/account-session.svelte.ts';
import type { ChangePage } from '#lib/features/changes/api.ts';
import type { ApiOutcome } from '#lib/api/client.ts';
import { ADA, FakeDraftServer, FakeLocalDrafts } from '../drafts/fake-services.ts';
import StudioStart from '../StudioStart.svelte';

const EMPTY_DOCUMENT = { schema: 1, root: 'a', nodes: {}, sources: {} };

let mounted: Record<string, unknown> | undefined;

afterEach(async () => {
	if (mounted) await unmount(mounted);
	mounted = undefined;
});

function publishedPage(): ApiOutcome<ChangePage> {
	return {
		ok: true,
		value: {
			nextCursor: null,
			changes: [
				{
					id: 'change-1',
					kind: 'revision',
					createdAt: '2026-12-21T09:00:00Z',
					article: {
						id: 'basalt',
						language: 'en',
						slug: 'basalt',
						title: 'Basalt',
						titleRedacted: false
					},
					actor: null,
					revision: null,
					details: null
				}
			]
		}
	};
}

function openStart(server: FakeDraftServer, published: () => ApiOutcome<ChangePage>) {
	const account = new AccountSession();
	account.signedIn(ADA);
	const StartWithAccount: Component<ComponentProps<typeof StudioStart>> = (internals, props) => {
		setAccountSession(account);
		return StudioStart(internals, props);
	};
	const loadPublished = vi.fn(() => Promise.resolve(published()));
	mounted = mount(StartWithAccount, {
		target: document.body,
		props: { api: server, local: new FakeLocalDrafts(), loadPublished }
	});
	return loadPublished;
}

describe('the Studio start page', () => {
	it('lists drafts and published articles by section', async () => {
		const server = new FakeDraftServer();
		await server.create(
			`csrf-${ADA.id}`,
			{ kind: 'new', slug: null, language: 'de' },
			EMPTY_DOCUMENT,
			0
		);
		const loadPublished = openStart(server, publishedPage);

		const table = page.getByRole('table');
		await expect.element(table.getByRole('link', { name: 'Basalt' })).toBeVisible();
		await expect.element(table.getByRole('link', { name: 'Granite' })).toBeVisible();
		expect(loadPublished).toHaveBeenCalledWith(ADA.username);
		await expect.element(table.getByText('German')).toBeVisible();

		await page.getByRole('button', { name: 'Published' }).click();
		await expect.element(page.getByRole('heading', { name: 'Published' })).toBeVisible();
		await expect
			.element(page.getByRole('button', { name: 'Published' }))
			.toHaveAttribute('aria-current', 'true');
		expect(table.getByRole('link', { name: 'Granite' }).elements()).toHaveLength(0);

		await page.getByRole('button', { name: 'Recent' }).click();
		await userEvent.fill(page.getByRole('searchbox', { name: 'Search by title' }), 'bas');
		await expect.element(table.getByRole('link', { name: 'Basalt' })).toBeVisible();
		expect(table.getByRole('link', { name: 'Granite' }).elements()).toHaveLength(0);

		await userEvent.fill(page.getByRole('searchbox', { name: 'Search by title' }), 'quartz');
		await expect.element(page.getByText('No documents match your search.')).toBeVisible();
	});

	it('teaches what to do when there is nothing yet', async () => {
		openStart(new FakeDraftServer(), () => ({
			ok: true,
			value: { nextCursor: null, changes: [] }
		}));

		await expect.element(page.getByText(/Nothing here yet/)).toBeVisible();
		await page.getByRole('button', { name: 'Drafts' }).click();
		await expect.element(page.getByText(/No drafts yet/)).toBeVisible();
		const templates = page.getByRole('list', { name: 'Templates' });
		await expect.element(templates.getByRole('link', { name: /^Blank/ })).toBeVisible();
	});

	it('keeps drafts visible when published articles cannot be loaded', async () => {
		const server = new FakeDraftServer();
		await server.create(
			`csrf-${ADA.id}`,
			{ kind: 'new', slug: null, language: 'en' },
			EMPTY_DOCUMENT,
			0
		);
		openStart(server, () => ({
			ok: false,
			failure: { kind: 'unreachable' }
		}));

		await expect.element(page.getByRole('link', { name: 'Granite' })).toBeVisible();
		await expect.element(page.getByText(/published articles could not be loaded/)).toBeVisible();
	});

	it('opens a published article or starts a translation from a dialog', async () => {
		openStart(new FakeDraftServer(), publishedPage);

		await page.getByRole('button', { name: /Translate/ }).click();
		const dialog = page.getByRole('dialog', { name: 'Translate an article' });
		await expect.element(dialog).toBeVisible();
		await expect.element(dialog.getByRole('button', { name: 'Continue' })).toBeVisible();
		await userEvent.keyboard('{Escape}');
		await expect.element(dialog).not.toBeInTheDocument();

		await page.getByRole('button', { name: /Open article/ }).click();
		await expect.element(page.getByRole('dialog', { name: 'Open article' })).toBeVisible();
	});
});
