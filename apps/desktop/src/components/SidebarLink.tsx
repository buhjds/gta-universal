import { NavSection } from '../types';

interface SidebarLinkProps {
  section: NavSection;
  isActive: boolean;
  onClick: () => void;
}

export function SidebarLink({ section, isActive, onClick }: SidebarLinkProps) {
  return (
    <button
      onClick={onClick}
      className={`sidebar-link w-full ${isActive ? 'sidebar-link-active' : ''}`}
      aria-current={isActive ? 'page' : undefined}
    >
      <span className={`flex-shrink-0 ${isActive ? 'text-dark-accent' : ''}`}>{section.icon}</span>
      <span className="flex-1 truncate">{section.label}</span>
      {section.badge !== undefined && section.badge > 0 && (
        <span className="flex-shrink-0 px-2 py-0.5 text-xs font-medium bg-dark-accent/20 text-dark-accent rounded-full">
          {section.badge}
        </span>
      )}
    </button>
  );
}