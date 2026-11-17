import type { ProjectSummary } from './project-store';

/** The project cards' state: whose ⋮ menu is open, and which card is renaming or confirming a delete. */
export class RecentList {
  menuFor = $state<string | null>(null);
  renaming = $state<string | null>(null);
  draft = $state('');
  confirming = $state<string | null>(null);

  toggleMenu(id: string): void {
    const open = this.menuFor !== id;
    this.cancel();
    this.menuFor = open ? id : null;
  }

  startRename(project: ProjectSummary): void {
    this.cancel();
    this.renaming = project.id;
    this.draft = project.name;
  }

  askDelete(id: string): void {
    this.cancel();
    this.confirming = id;
  }

  cancel(): void {
    this.menuFor = null;
    this.renaming = null;
    this.confirming = null;
  }
}
