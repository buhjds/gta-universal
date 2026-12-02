import { createContext, useContext, useState, useEffect, useCallback, ReactNode } from 'react';
import { themes, Theme, ThemeId, themeOrder } from '../theme';

interface ThemeContextType {
  currentTheme: Theme;
  setTheme: (themeId: ThemeId) => void;
  availableThemes: Theme[];
}

const ThemeContext = createContext<ThemeContextType | undefined>(undefined);

const THEME_STORAGE_KEY = 'gta-universal-theme';

export function ThemeProvider({ children }: { children: ReactNode }) {
  const [currentTheme, setCurrentTheme] = useState<Theme>(() => {
    const saved = localStorage.getItem(THEME_STORAGE_KEY) as ThemeId | null;
    if (saved && themes[saved]) {
      return themes[saved];
    }
    return themes['gta-universal-dark'];
  });

  const setTheme = useCallback((themeId: ThemeId) => {
    const theme = themes[themeId];
    if (theme) {
      setCurrentTheme(theme);
      localStorage.setItem(THEME_STORAGE_KEY, themeId);
      applyTheme(theme);
    }
  }, []);

  useEffect(() => {
    applyTheme(currentTheme);
  }, [currentTheme]);

  return (
    <ThemeContext.Provider value={{ currentTheme, setTheme, availableThemes: themeOrder.map(id => themes[id]) }}>
      {children}
    </ThemeContext.Provider>
  );
}

export function useTheme() {
  const context = useContext(ThemeContext);
  if (!context) {
    throw new Error('useTheme must be used within a ThemeProvider');
  }
  return context;
}

function applyTheme(theme: Theme) {
  const root = document.documentElement;
  const colors = theme.colors;
  
  Object.entries(colors).forEach(([key, value]) => {
    root.style.setProperty(`--color-${key.replace(/([A-Z])/g, '-$1').toLowerCase()}`, value);
  });
  
  root.style.setProperty('--font-family', theme.fontFamily);
  root.style.setProperty('--border-radius', theme.borderRadius);
  root.style.setProperty('--transition-duration', theme.transitionDuration);
  
  document.body.style.backgroundColor = colors.bg;
  document.body.style.color = colors.text;
}