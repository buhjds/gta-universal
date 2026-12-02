export interface GameArtwork {
  gameId: string;
  title: string;
  steamAppId: number | null;
  cover: string | null;
  header: string | null;
  hero: string | null;
  accentColor: string;
  gradientFrom: string;
  gradientTo: string;
}

const STEAM_CDN = 'https://cdn.akamai.steamstatic.com/steam/apps';

function steamArtwork(appId: number) {
  return {
    cover: `${STEAM_CDN}/${appId}/library_600x900_2x.jpg`,
    header: `${STEAM_CDN}/${appId}/header.jpg`,
    hero: `${STEAM_CDN}/${appId}/library_hero.jpg`,
  };
}

export const artworkRegistry: Record<string, GameArtwork> = {
  gta3: {
    gameId: 'gta3',
    title: 'Grand Theft Auto III',
    steamAppId: 12100,
    ...steamArtwork(12100),
    accentColor: '#2a8fd6',
    gradientFrom: '#0d2438',
    gradientTo: '#1a4a6b',
  },
  gtavc: {
    gameId: 'gtavc',
    title: 'Grand Theft Auto: Vice City',
    steamAppId: 12110,
    ...steamArtwork(12110),
    accentColor: '#ff2d95',
    gradientFrom: '#2a0a3e',
    gradientTo: '#6b1a5c',
  },
  gtasa: {
    gameId: 'gtasa',
    title: 'Grand Theft Auto: San Andreas',
    steamAppId: 12120,
    ...steamArtwork(12120),
    accentColor: '#ff8c00',
    gradientFrom: '#2a1a08',
    gradientTo: '#6b4a1a',
  },
  gta4: {
    gameId: 'gta4',
    title: 'Grand Theft Auto IV',
    steamAppId: 12210,
    ...steamArtwork(12210),
    accentColor: '#6b9bd9',
    gradientFrom: '#1a1a1e',
    gradientTo: '#3a3a44',
  },
  gta5: {
    gameId: 'gta5',
    title: 'Grand Theft Auto V',
    steamAppId: 271590,
    ...steamArtwork(271590),
    accentColor: '#ff6b2e',
    gradientFrom: '#0a1a1a',
    gradientTo: '#1a4a4a',
  },
  gta6: {
    gameId: 'gta6',
    title: 'Grand Theft Auto VI',
    steamAppId: null,
    cover: null,
    header: null,
    hero: null,
    accentColor: '#ff5470',
    gradientFrom: '#1a0a14',
    gradientTo: '#4a1a2e',
  },
  gtalcs: {
    gameId: 'gtalcs',
    title: 'Grand Theft Auto: Liberty City Stories',
    steamAppId: null,
    cover: null,
    header: null,
    hero: null,
    accentColor: '#7ec47e',
    gradientFrom: '#0d2a18',
    gradientTo: '#1a5a3a',
  },
  gtavcs: {
    gameId: 'gtavcs',
    title: 'Grand Theft Auto: Vice City Stories',
    steamAppId: null,
    cover: null,
    header: null,
    hero: null,
    accentColor: '#00d4aa',
    gradientFrom: '#0a2a24',
    gradientTo: '#1a5a4a',
  },
};

const FALLBACK: GameArtwork = {
  gameId: 'unknown',
  title: 'Unknown Game',
  steamAppId: null,
  cover: null,
  header: null,
  hero: null,
  accentColor: '#c9a84c',
  gradientFrom: '#161616',
  gradientTo: '#2a2a2a',
};

export function getArtwork(gameId: string): GameArtwork {
  return artworkRegistry[gameId] ?? { ...FALLBACK, gameId };
}

export function getCoverUrl(gameId: string): string | null {
  return getArtwork(gameId).cover;
}

export function getHeaderUrl(gameId: string): string | null {
  return getArtwork(gameId).header;
}

export function getHeroUrl(gameId: string): string | null {
  return getArtwork(gameId).hero;
}

export function getAccentColor(gameId: string): string {
  return getArtwork(gameId).accentColor;
}

export function getGradient(gameId: string): { from: string; to: string } {
  const art = getArtwork(gameId);
  return { from: art.gradientFrom, to: art.gradientTo };
}