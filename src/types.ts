export type Theme = "system" | "light" | "dark";
export interface PlatformFacts {
  os: string;
  architecture: string;
  logical_processors: number | null;
  total_memory_bytes: number | null;
  native_adapter: boolean;
}
export interface Event {
  id: number;
  created_at: string;
  kind: string;
  message: string;
}
export interface Dashboard {
  version: string;
  schema_version: number;
  platform: PlatformFacts;
  theme: Theme;
  events: Event[];
  smoke_test: boolean;
}
export type Page =
  | "Overview"
  | "Projects"
  | "Technology catalog"
  | "Environment setup"
  | "Dependencies"
  | "Runtimes"
  | "Downloads"
  | "Installations"
  | "Local servers"
  | "Databases"
  | "Cloud integrations"
  | "Compatibility"
  | "Activity"
  | "Settings"
  | "Updates";
