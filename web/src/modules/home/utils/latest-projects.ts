import type { ProjectSummary } from '../../projects';

/** An applet the home page can point back into. */
export interface NamedApplet {
  readonly id: string;
  readonly name: string;
}

/** One "continue where you left off" link: an applet's most recent project. */
export interface LatestProject {
  readonly appletId: string;
  readonly appletName: string;
  readonly projectId: string;
  readonly projectName: string;
  readonly updatedAt: number;
}

/**
 * Each applet's most recently changed project, in the applets' order.
 * Applets with no projects are left out.
 */
export function latestProjects(
  projects: readonly ProjectSummary[],
  applets: readonly NamedApplet[],
): LatestProject[] {
  const latest: LatestProject[] = [];
  for (const applet of applets) {
    let newest: ProjectSummary | undefined;
    for (const project of projects) {
      if (project.applet !== applet.id) continue;
      if (!newest || project.updatedAt > newest.updatedAt) newest = project;
    }
    if (newest) {
      latest.push({
        appletId: applet.id,
        appletName: applet.name,
        projectId: newest.id,
        projectName: newest.name,
        updatedAt: newest.updatedAt,
      });
    }
  }
  return latest;
}
