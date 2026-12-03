import type { Page } from "./types";
export interface NavItem {
  name: Page;
  icon: string;
  phase: number;
  description: string;
}
export const navigation: { group: string; items: NavItem[] }[] = [
  {
    group: "WORKSPACE",
    items: [
      {
        name: "Overview",
        icon: "grid",
        phase: 2,
        description: "Local environment overview",
      },
      {
        name: "Projects",
        icon: "folder",
        phase: 8,
        description: "Create, import and run development projects.",
      },
      {
        name: "Technology catalog",
        icon: "layers",
        phase: 3,
        description:
          "Browse languages, frameworks, runtimes and official releases.",
      },
      {
        name: "Environment setup",
        icon: "sliders",
        phase: 5,
        description: "Review a guided dependency installation plan.",
      },
    ],
  },
  {
    group: "DEVELOPMENT",
    items: [
      {
        name: "Dependencies",
        icon: "box",
        phase: 5,
        description: "Inspect manifests and resolve missing requirements.",
      },
      {
        name: "Runtimes",
        icon: "code",
        phase: 7,
        description: "Install and switch isolated runtime versions.",
      },
      {
        name: "Downloads",
        icon: "download",
        phase: 6,
        description: "Queue, verify and resume official downloads.",
      },
      {
        name: "Installations",
        icon: "check",
        phase: 6,
        description: "Review and approve installation plans.",
      },
      {
        name: "Local servers",
        icon: "server",
        phase: 9,
        description: "Manage isolated development services.",
      },
      {
        name: "Databases",
        icon: "database",
        phase: 10,
        description: "Connect to local and remote database engines.",
      },
      {
        name: "Cloud integrations",
        icon: "cloud",
        phase: 10,
        description: "Connect to supported cloud provider APIs.",
      },
    ],
  },
  {
    group: "SYSTEM",
    items: [
      {
        name: "Compatibility",
        icon: "monitor",
        phase: 4,
        description: "Hardware and operating system requirements.",
      },
      {
        name: "Activity",
        icon: "activity",
        phase: 2,
        description: "Local application activity.",
      },
      {
        name: "Settings",
        icon: "settings",
        phase: 2,
        description: "Configure DevUnison appearance.",
      },
      {
        name: "Updates",
        icon: "refresh",
        phase: 12,
        description: "Review signed application updates.",
      },
    ],
  },
];
export const pages = navigation.flatMap((x) => x.items);
export function searchPages(query: string) {
  const needle = query.trim().toLowerCase();
  return needle
    ? pages.filter((x) => x.name.toLowerCase().includes(needle))
    : [];
}
export function formatMemory(bytes: number | null) {
  return bytes === null || !Number.isFinite(bytes) || bytes < 0
    ? "Unknown"
    : (bytes / 1073741824).toFixed(1) + " GiB";
}
export function readableError(e: unknown) {
  if (
    typeof e === "object" &&
    e !== null &&
    "message" in e &&
    typeof e.message === "string"
  )
    return e.message;
  return "DevUnison could not complete the request. Check the local app and retry.";
}
