// SPDX-License-Identifier: AGPL-3.0-only

import type { Change } from './api.ts';

const DAY_LENGTH = 'yyyy-mm-dd'.length;

export interface ChangeDay {
	day: string;
	timestamp: string;
	changes: Change[];
}

export function repeatsPreviousArticle(changes: readonly Change[], index: number): boolean {
	return index > 0 && changes[index - 1].article.id === changes[index].article.id;
}

export function groupChangesByDay(changes: readonly Change[]): ChangeDay[] {
	const days: ChangeDay[] = [];
	for (const change of changes) {
		const day = new Date(change.createdAt).toISOString().slice(0, DAY_LENGTH);
		const last = days.at(-1);
		if (last?.day === day) last.changes.push(change);
		else days.push({ day, timestamp: change.createdAt, changes: [change] });
	}
	return days;
}

export interface ChangeDaySummary {
	changes: number;
	createdArticles: number;
	accounts: number;
}

export function summarizeChangeDay(day: ChangeDay): ChangeDaySummary {
	const accounts = new Set(
		day.changes.flatMap((change) => (change.actor ? [change.actor.id] : []))
	);
	return {
		changes: day.changes.length,
		createdArticles: day.changes.filter((change) => change.kind === 'created').length,
		accounts: accounts.size
	};
}
