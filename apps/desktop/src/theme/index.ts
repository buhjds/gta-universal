export type ThemeId = 
  | 'gta-universal-dark'
  | 'gta3'
  | 'gtavc'
  | 'gtasa'
  | 'gta4'
  | 'gta5'
  | 'light';

export interface ThemeColors {
  // Base colors
  bg: string;
  bgSecondary: string;
  bgCard: string;
  bgCardHover: string;
  border: string;
  borderSubtle: string;
  
  // Text colors
  text: string;
  textSecondary: string;
  textMuted: string;
  textInverse: string;
  
  // Accent colors
  accent: string;
  accentHover: string;
  accentMuted: string;
  accentSoft: string;
  
  // Status colors
  success: string;
  successSoft: string;
  warning: string;
  warningSoft: string;
  error: string;
  errorSoft: string;
  info: string;
  infoSoft: string;
  
  // Game-specific colors
  gameAccent: string;
  gameAccentSoft: string;

  // Overlay colors
  overlay?: string;
  modalBg?: string;
}

export interface Theme {
  id: ThemeId;
  name: string;
  description: string;
  colors: ThemeColors;
  fontFamily: string;
  borderRadius: string;
  transitionDuration: string;
}

export const themes: Record<ThemeId, Theme> = {
  'gta-universal-dark': {
    id: 'gta-universal-dark',
    name: 'GTA Universal Dark',
    description: 'Default premium charcoal and red theme',
    colors: {
      bg: '#0a0a0b',
      bgSecondary: '#121213',
      bgCard: '#18181b',
      bgCardHover: '#1f1f23',
      border: '#2a2a2e',
      borderSubtle: '#222226',
      text: '#f4f4f5',
      textSecondary: '#d4d4d8',
      textMuted: '#888893',
      textInverse: '#0a0a0b',
      accent: '#e53e3e',
      accentHover: '#fc4747',
      accentMuted: '#c53030',
      accentSoft: '#e53e3e20',
      success: '#22c55e',
      successSoft: '#22c55e20',
      warning: '#f59e0b',
      warningSoft: '#f59e0b20',
      error: '#ef4444',
      errorSoft: '#ef444420',
      info: '#3b82f6',
      infoSoft: '#3b82f620',
      gameAccent: '#e53e3e',
      gameAccentSoft: '#e53e3e20',
    },
    fontFamily: '"Inter", "Segoe UI", system-ui, sans-serif',
    borderRadius: '12px',
    transitionDuration: '200ms',
  },
  'gta3': {
    id: 'gta3',
    name: 'GTA III',
    description: 'Dark blue, gray and industrial tones',
    colors: {
      bg: '#080d14',
      bgSecondary: '#0d141e',
      bgCard: '#121d2d',
      bgCardHover: '#172538',
      border: '#1e3044',
      borderSubtle: '#172538',
      text: '#e8ecf1',
      textSecondary: '#b8c8d8',
      textMuted: '#788898',
      textInverse: '#080d14',
      accent: '#2a8fd6',
      accentHover: '#3a9fe6',
      accentMuted: '#1a7fc6',
      accentSoft: '#2a8fd620',
      success: '#2ea04f',
      successSoft: '#2ea04f20',
      warning: '#d4a017',
      warningSoft: '#d4a01720',
      error: '#cf222e',
      errorSoft: '#cf222e20',
      info: '#58a6ff',
      infoSoft: '#58a6ff20',
      gameAccent: '#2a8fd6',
      gameAccentSoft: '#2a8fd620',
    },
    fontFamily: '"Inter", "Segoe UI", system-ui, sans-serif',
    borderRadius: '10px',
    transitionDuration: '200ms',
  },
  'gtavc': {
    id: 'gtavc',
    name: 'Vice City',
    description: 'Neon pink, cyan and purple',
    colors: {
      bg: '#0f051a',
      bgSecondary: '#1a0a2e',
      bgCard: '#251040',
      bgCardHover: '#2f154d',
      border: '#3d1a5c',
      borderSubtle: '#2f154d',
      text: '#f8f0ff',
      textSecondary: '#e8d0f8',
      textMuted: '#a880b8',
      textInverse: '#0f051a',
      accent: '#ff2d95',
      accentHover: '#ff5db8',
      accentMuted: '#e02080',
      accentSoft: '#ff2d9520',
      success: '#00d4aa',
      successSoft: '#00d4aa20',
      warning: '#ffcc00',
      warningSoft: '#ffcc0020',
      error: '#ff3366',
      errorSoft: '#ff336620',
      info: '#00ffff',
      infoSoft: '#00ffff20',
      gameAccent: '#ff2d95',
      gameAccentSoft: '#ff2d9520',
    },
    fontFamily: '"Inter", "Segoe UI", system-ui, sans-serif',
    borderRadius: '14px',
    transitionDuration: '250ms',
  },
  'gtasa': {
    id: 'gtasa',
    name: 'San Andreas',
    description: 'Warm orange, amber and green accents',
    colors: {
      bg: '#1a1008',
      bgSecondary: '#26180d',
      bgCard: '#2d1e10',
      bgCardHover: '#382513',
      border: '#4a3015',
      borderSubtle: '#382513',
      text: '#fff8f0',
      textSecondary: '#ffe8d0',
      textMuted: '#b89060',
      textInverse: '#1a1008',
      accent: '#ff8c00',
      accentHover: '#ffa020',
      accentMuted: '#cc7000',
      accentSoft: '#ff8c0020',
      success: '#4ade80',
      successSoft: '#4ade8020',
      warning: '#ffb800',
      warningSoft: '#ffb80020',
      error: '#ff4d4d',
      errorSoft: '#ff4d4d20',
      info: '#60a5fa',
      infoSoft: '#60a5fa20',
      gameAccent: '#ff8c00',
      gameAccentSoft: '#ff8c0020',
    },
    fontFamily: '"Inter", "Segoe UI", system-ui, sans-serif',
    borderRadius: '10px',
    transitionDuration: '200ms',
  },
  'gta4': {
    id: 'gta4',
    name: 'GTA IV',
    description: 'Dark urban gray, blue and muted amber',
    colors: {
      bg: '#0c0c0d',
      bgSecondary: '#141416',
      bgCard: '#1c1c1f',
      bgCardHover: '#242428',
      border: '#2e2e32',
      borderSubtle: '#222226',
      text: '#eaeaea',
      textSecondary: '#c4c4c4',
      textMuted: '#888888',
      textInverse: '#0c0c0d',
      accent: '#6b9bd9',
      accentHover: '#8bc0e0',
      accentMuted: '#4a7ab8',
      accentSoft: '#6b9bd920',
      success: '#7ec47e',
      successSoft: '#7ec47e20',
      warning: '#d4a84e',
      warningSoft: '#d4a84e20',
      error: '#d96b6b',
      errorSoft: '#d96b6b20',
      info: '#8ab4f8',
      infoSoft: '#8ab4f820',
      gameAccent: '#6b9bd9',
      gameAccentSoft: '#6b9bd920',
    },
    fontFamily: '"Inter", "Segoe UI", system-ui, sans-serif',
    borderRadius: '8px',
    transitionDuration: '150ms',
  },
  'gta5': {
    id: 'gta5',
    name: 'GTA V',
    description: 'Dark charcoal, orange and teal',
    colors: {
      bg: '#0a0c0c',
      bgSecondary: '#121616',
      bgCard: '#181d1d',
      bgCardHover: '#1e2424',
      border: '#242b2b',
      borderSubtle: '#1c2222',
      text: '#f0f4f4',
      textSecondary: '#c8d4d4',
      textMuted: '#889898',
      textInverse: '#0a0c0c',
      accent: '#ff6b2e',
      accentHover: '#ff854f',
      accentMuted: '#e05826',
      accentSoft: '#ff6b2e20',
      success: '#2ec4b6',
      successSoft: '#2ec4b620',
      warning: '#ffb020',
      warningSoft: '#ffb02020',
      error: '#f04e4e',
      errorSoft: '#f04e4e20',
      info: '#50c8d8',
      infoSoft: '#50c8d820',
      gameAccent: '#ff6b2e',
      gameAccentSoft: '#ff6b2e20',
    },
    fontFamily: '"Inter", "Segoe UI", system-ui, sans-serif',
    borderRadius: '10px',
    transitionDuration: '200ms',
  },
  'light': {
    id: 'light',
    name: 'Light Theme',
    description: 'A polished light interface',
    colors: {
      bg: '#fafafa',
      bgSecondary: '#f4f4f5',
      bgCard: '#ffffff',
      bgCardHover: '#fafafa',
      border: '#e4e4e7',
      borderSubtle: '#eaeaea',
      text: '#18181b',
      textSecondary: '#3f3f46',
      textMuted: '#a1a1aa',
      textInverse: '#ffffff',
      accent: '#dc2626',
      accentHover: '#ef4444',
      accentMuted: '#b91c1c',
      accentSoft: '#dc262615',
      success: '#16a34a',
      successSoft: '#16a34a15',
      warning: '#d97706',
      warningSoft: '#d9770615',
      error: '#dc2626',
      errorSoft: '#dc262615',
      info: '#2563eb',
      infoSoft: '#2563eb15',
      gameAccent: '#dc2626',
      gameAccentSoft: '#dc262615',
    },
    fontFamily: '"Inter", "Segoe UI", system-ui, sans-serif',
    borderRadius: '10px',
    transitionDuration: '200ms',
  },
};

export const themeOrder: ThemeId[] = [
  'gta-universal-dark',
  'gta3',
  'gtavc',
  'gtasa',
  'gta4',
  'gta5',
  'light',
];

export function getTheme(id: ThemeId): Theme {
  return themes[id] || themes['gta-universal-dark'];
}

export function getThemeColors(theme: Theme): ThemeColors {
  return theme.colors;
}