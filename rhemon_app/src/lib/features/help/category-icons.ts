// SPDX-License-Identifier: AGPL-3.0-only

import BookOpen from '@lucide/svelte/icons/book-open';
import CodeXml from '@lucide/svelte/icons/code-xml';
import Compass from '@lucide/svelte/icons/compass';
import Flag from '@lucide/svelte/icons/flag';
import Image from '@lucide/svelte/icons/image';
import LifeBuoy from '@lucide/svelte/icons/life-buoy';
import MountainSnow from '@lucide/svelte/icons/mountain-snow';
import Palette from '@lucide/svelte/icons/palette';
import PenLine from '@lucide/svelte/icons/pen-line';
import Scale from '@lucide/svelte/icons/scale';
import Server from '@lucide/svelte/icons/server';
import Shield from '@lucide/svelte/icons/shield';
import Users from '@lucide/svelte/icons/users';
import type { HelpCategorySlug } from './categories.ts';

export const HELP_CATEGORY_ICONS: Record<HelpCategorySlug, typeof Compass> = {
	'getting-started': Compass,
	'account-security': Shield,
	'reading-discovering': BookOpen,
	'writing-editing': PenLine,
	studio: Palette,
	'media-licensing': Image,
	community: Users,
	'safety-moderation': Flag,
	'policies-guidelines': Scale,
	summit: MountainSnow,
	developers: CodeXml,
	'self-hosting': Server,
	troubleshooting: LifeBuoy
};
