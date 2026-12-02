import { NavSection } from '../types';
import { SidebarLink } from './SidebarLink';

interface SidebarProps {
  activeSection: NavSection['id'];
  onNavigate: (section: NavSection['id']) => void;
  stats?: {
    installedCount: number;
    modsCount: number;
    savesCount: number;
  };
}

const navSections: NavSection[] = [
  {
    id: 'dashboard',
    label: 'Dashboard',
    icon: (
      <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M3 12l2-2m0 0l5.5-5.5M12 3l2 2m0 0l5.5 5.5M21 12l-2-2m0 0l-5.5-5.5M3 12v7a2 2 0 002 2h14a2 2 0 002-2v-7" />
      </svg>
    ),
    badge: undefined,
  },
  {
    id: 'library',
    label: 'Library',
    icon: (
      <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6a2 2 0 012-2h2a2 2 0 012 2v12a2 2 0 01-2 2H6a2 2 0 01-2-2V6z" />
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M14 6a2 2 0 012-2h2a2 2 0 012 2v12a2 2 0 01-2 2h-2a2 2 0 01-2-2V6z" />
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 6a2 2 0 012-2h2a2 2 0 012 2v12a2 2 0 01-2 2H11a2 2 0 01-2-2V6z" />
      </svg>
    ),
    badge: undefined,
  },
  {
    id: 'installations',
    label: 'Installations',
    icon: (
      <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 10v6m0 0l-3-3m3 3l3-3m2 8H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
      </svg>
    ),
    badge: undefined,
  },
  {
    id: 'compatibility',
    label: 'Compatibility',
    icon: (
      <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
      </svg>
    ),
    badge: undefined,
  },
  {
    id: 'mods',
    label: 'Mods',
    icon: (
      <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12" />
      </svg>
    ),
    badge: undefined,
  },
  {
    id: 'performance',
    label: 'Performance',
    icon: (
      <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2a2 2 0 002-2zm0 0V9a2 2 0 012-2h2a2 2 0 012 2v10m-6 0a2 2 0 002 2h2a2 2 0 002-2m0 0V5a2 2 0 012-2h2a2 2 0 012 2v14a2 2 0 01-2 2h-2a2 2 0 01-2-2z" />
      </svg>
    ),
    badge: undefined,
  },
  {
    id: 'saves',
    label: 'Saves',
    icon: (
      <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 7h12m0 0l-4-4m4 4l-4 4m0 6H4m0 0l4 4m-4-4l4-4" />
      </svg>
    ),
    badge: undefined,
  },
  {
    id: 'remoteplay',
    label: 'Remote Play',
    icon: (
      <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M3 12h18M3 12l4-4m-4 4l4 4m14-4l-4-4m4 4l-4 4M5 5h14a2 2 0 012 2v10a2 2 0 01-2 2H5a2 2 0 01-2-2V7a2 2 0 012-2z" />
      </svg>
    ),
    badge: undefined,
  },
  {
    id: 'settings',
    label: 'Settings',
    icon: (
      <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
      </svg>
    ),
    badge: undefined,
  },
];

export function Sidebar({ activeSection, onNavigate, stats }: SidebarProps) {
  const sectionsWithBadges = navSections.map((section) => {
    let badge = section.badge;
    if (section.id === 'installations') badge = stats?.installedCount;
    if (section.id === 'mods') badge = stats?.modsCount;
    if (section.id === 'saves') badge = stats?.savesCount;
    return { ...section, badge };
  });

  const groups: { label: string; ids: NavSection['id'][] }[] = [
    { label: 'Menu', ids: ['dashboard', 'library', 'mods'] },
    { label: 'Manage', ids: ['installations', 'downloads' as NavSection['id'], 'saves', 'profiles' as NavSection['id']].filter((id) => navSections.some((s) => s.id === id)) as NavSection['id'][] },
    { label: 'System', ids: ['remoteplay', 'performance', 'settings'] },
  ];

  return (
    <aside className="fixed left-0 top-0 bottom-0 w-[180px] bg-dark-surface border-r border-dark-border flex flex-col z-10">
      <div className="px-4 py-4 border-b border-dark-border flex items-center gap-2.5">
        <div className="w-8 h-8 rounded-lg flex items-center justify-center shadow-lg shadow-dark-accent/40" style={{ backgroundImage: 'linear-gradient(135deg,#A13CFF,#168BFF)' }}>
          <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 24 24"><path d="M12 2l2.4 7.4H22l-6 4.4 2.3 7.2L12 16.6 5.7 21l2.3-7.2-6-4.4h7.6z"/></svg>
        </div>
        <div className="min-w-0">
          <h1 className="font-display text-base text-dark-text tracking-wide leading-none truncate">GTA Universal</h1>
          <p className="text-[9px] text-dark-muted mt-0.5 font-mono">v0.1.0-alpha</p>
        </div>
      </div>

      <nav className="flex-1 p-2 space-y-3 overflow-y-auto scrollbar-thin">
        {groups.map((group) => {
          const items = group.ids
            .map((id) => sectionsWithBadges.find((s) => s.id === id))
            .filter((s): s is NonNullable<typeof s> => Boolean(s));
          if (items.length === 0) return null;
          return (
            <div key={group.label} className="space-y-1">
              <p className="px-3 text-[10px] font-semibold uppercase tracking-widest text-dark-muted/70">{group.label}</p>
              {items.map((section) => (
                <SidebarLink
                  key={section.id}
                  section={section}
                  isActive={activeSection === section.id}
                  onClick={() => onNavigate(section.id)}
                />
              ))}
            </div>
          );
        })}
      </nav>

      <div className="p-3 border-t border-dark-border">
        <div className="text-[11px] text-dark-muted flex items-center gap-2">
          <span className="w-2 h-2 rounded-full bg-green-500"></span>
          Database connected
        </div>
      </div>
    </aside>
  );
}