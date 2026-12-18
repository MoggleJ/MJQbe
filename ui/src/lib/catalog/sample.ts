/**
 * Catalogue d'exemple embarqué (choix temporaire, voir
 * docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md). Il sera remplacé par la base
 * SQLite de #6, servie par l'API locale : seul `sampleSource` change.
 */
import { BRANDS, GLYPHS } from './logos';
import type { AppLogo, Catalog, CatalogSource, ForYouItem } from './types';

const brand = (name: keyof typeof BRANDS, bg?: string, fg = '#FFFFFF'): AppLogo => ({
  kind: 'brand',
  path: BRANDS[name].path,
  bg: bg ?? BRANDS[name].hex,
  fg,
});
const glyph = (name: keyof typeof GLYPHS, bg: string, fg: string): AppLogo => ({
  kind: 'glyph',
  path: GLYPHS[name],
  bg,
  fg,
});

export const SAMPLE_CATALOG: Catalog = {
  categories: [
    { id: 'streaming', name: { fr: 'Streaming', en: 'Streaming' }, order: 1 },
    { id: 'music', name: { fr: 'Musique', en: 'Music' }, order: 2 },
    { id: 'web', name: { fr: 'Web', en: 'Web' }, order: 3 },
    { id: 'system', name: { fr: 'Système', en: 'System' }, order: 4 },
  ],
  apps: [
    { id: 'netflix', name: 'Netflix', kind: 'web-drm', url: 'https://www.netflix.com/', category: 'streaming', logo: brand('netflix') },
    { id: 'youtube', name: 'YouTube', kind: 'web', url: 'https://www.youtube.com/tv', category: 'streaming', logo: brand('youtube') },
    { id: 'twitch', name: 'Twitch', kind: 'web', url: 'https://www.twitch.tv/', category: 'streaming', logo: brand('twitch') },
    {
      id: 'disney-plus',
      name: 'Disney+',
      kind: 'web-drm',
      url: 'https://www.disneyplus.com/',
      category: 'streaming',
      logo: { kind: 'text', text: 'D+', bg: '#0E2A6E', fg: '#FFFFFF' },
      keywords: ['disney'],
    },
    {
      id: 'jellyfin',
      name: 'Jellyfin',
      kind: 'server',
      url: 'http://serveur.local:8096/',
      category: 'streaming',
      logo: brand('jellyfin'),
      requiresServer: true,
    },
    { id: 'spotify', name: 'Spotify', kind: 'web-drm', url: 'https://open.spotify.com/', category: 'music', logo: brand('spotify', undefined, '#000000') },
    {
      id: 'browser',
      name: { fr: 'Navigateur', en: 'Browser' },
      kind: 'web',
      url: 'about:blank',
      category: 'web',
      logo: glyph('globe', '#1B2A33', '#7FD3F0'),
      keywords: ['web', 'internet'],
    },
    {
      id: 'weather',
      name: { fr: 'Météo', en: 'Weather' },
      kind: 'web',
      url: 'https://meteofrance.com/',
      category: 'web',
      logo: glyph('weather', '#2A2A18', '#F0DD7F'),
    },
    { id: 'github', name: 'GitHub', kind: 'web', url: 'https://github.com/', category: 'web', logo: brand('github', '#2D333B') },
    {
      id: 'settings',
      name: { fr: 'Paramètres', en: 'Settings' },
      kind: 'system',
      url: 'mjqbe://settings',
      category: 'system',
      logo: glyph('gear', '#2A303A', '#C5CCD8'),
    },
  ],
};

/** Favoris proposés au premier lancement (comme dans la maquette). */
export const DEFAULT_FAVORITES = ['netflix', 'youtube', 'twitch', 'disney-plus'];

/** Cartes « Pour vous » factices (vraie source en cache : #28, M6). */
export const SAMPLE_FOR_YOU: ForYouItem[] = [
  {
    id: 'n1',
    appId: 'netflix',
    title: { fr: 'Les Veilleurs · saison 2', en: 'The Watchers · season 2' },
    tag: 'new',
    art: {
      background: 'linear-gradient(160deg, #1B2340, #3A1518)',
      path: 'M0 90V62h14V50h12v14h10V42h16v48zM58 90V56h18v-9h10v43zM98 90V52h14v10h12V46h20v44zM126 14a9 9 0 1 0 .1 0z',
      fill: '#0B0D14',
    },
  },
  {
    id: 'n2',
    appId: 'youtube',
    title: { fr: 'Atelier Pixel · nouvelle vidéo', en: 'Pixel Workshop · new video' },
    tag: 'new',
    art: {
      background: 'linear-gradient(135deg, #3A1A16, #FF8A6B)',
      path: 'M40 26h12v12H40zM56 26h12v12H56zM72 42h12v12H72zM88 26h12v12H88zM104 42h12v12h-12zM56 58h12v12H56zM88 58h12v12H88z',
      fill: '#FFFFFF',
    },
  },
  {
    id: 'n3',
    appId: 'twitch',
    title: { fr: 'Soirée speedrun en direct', en: 'Speedrun night, live' },
    tag: 'live',
    art: { background: 'linear-gradient(135deg, #2A1D44, #9146FF)', path: 'M90 8 58 50h20l-10 32 36-46H86z', fill: '#F5E663' },
  },
  {
    id: 'n4',
    appId: 'disney-plus',
    title: { fr: 'Le Grand Voyage (1998)', en: 'The Long Journey (1998)' },
    tag: 'old',
    art: {
      background: 'linear-gradient(180deg, #F6B26B, #0E2A6E)',
      path: 'M0 90 40 48l20 22 30-42 70 62zM118 16a12 12 0 1 0 .1 0z',
      fill: '#0B1530',
    },
  },
];

export const sampleSource: CatalogSource = {
  load: async () => SAMPLE_CATALOG,
};
