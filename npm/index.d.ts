export interface BoundsSummary {
  width: number;
  height: number;
  aspect_ratio: number;
}

export interface LintSummary {
  errors: number;
  warnings: number;
  infos: number;
  total_issues: number;
  total_edge_crossings: number;
  nodes: number;
  edges: number;
  clusters: number;
  bounds: BoundsSummary;
}

export interface FixHint {
  action: string;
  suggestion: string;
  params?: Record<string, unknown>;
}

export interface LintIssue {
  rule: string;
  severity: "info" | "warning" | "error";
  message: string;
  elements: string[];
  location?: { x: number; y: number; width: number; height: number };
  points?: { x: number; y: number }[];
  fix: FixHint;
}

export interface LintReport {
  version: string;
  clean: boolean;
  summary: LintSummary;
  issues: LintIssue[];
}

export interface AppliedFix {
  rule: string;
  description: string;
}

export interface AutofixOutput {
  changed: boolean;
  semantics_preserved: boolean;
  mermaid: string;
  applied: AppliedFix[];
  before: { clean: boolean; summary: LintSummary };
  after: { clean: boolean; summary: LintSummary };
}

export interface ThemeContrast {
  node_text: number;
  edge_text: number;
  cluster_text: number;
  node_border: number;
  connector: number;
}

export interface ThemeInfo {
  name: string;
  aliases: string[];
  mode: "light" | "dark";
  style: "crisp" | "hand-drawn";
  description_en: string;
  description_zh: string;
  wcag_aa: boolean;
  contrast: ThemeContrast;
}

export interface ThemeFamilyGroup {
  family: "editorial_minimal" | "developer_ide" | "material_sketch" | "cjk";
  title_en: string;
  title_zh: string;
  themes: ThemeInfo[];
}

export interface ThemeCatalog {
  default_theme: string;
  recommended_default_for_docs: string;
  total: number;
  families: ThemeFamilyGroup[];
}

export function initWasm(wasmSource?: BufferSource | Response | string | URL): Promise<unknown>;
export function renderSvg(mermaid: string, theme?: string): Promise<string>;
export function renderPng(mermaid: string, theme?: string, scale?: number): Promise<Uint8Array>;
export function lintJson(mermaid: string, theme?: string): Promise<string>;
export function autofix(mermaid: string, theme?: string): Promise<AutofixOutput>;
export function listThemesJson(): Promise<string>;
export function version(): string;
