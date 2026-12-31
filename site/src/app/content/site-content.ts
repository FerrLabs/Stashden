export type Named = {
  title: string;
  body: string;
};

export type CodeBlock = {
  caption: string;
  code: string;
};

export type TableContent = {
  columns: string[];
  rows: string[][];
};

export type Chrome = {
  skipToContent: string;
  nav: { label: string; overview: string; install: string; docs: string; api: string };
  languageName: string;
  languageCurrent: string;
  footer: {
    tagline: string;
    linksLabel: string;
    licence: string;
    source: string;
    parent: string;
  };
};

export type Pictured = Named & {
  alt: string;
};

export type Step = Named & {
  command?: string;
};

export type HomeContent = {
  documentTitle: string;
  description: string;
  install: string;
  source: string;
  hero: { heading: string; lead: string; licence: string; alt: string };
  features: {
    heading: string;
    preview: Pictured;
    share: Pictured;
    versions: Pictured;
  };
  clients: { heading: string; lead: string; items: Named[]; api: string };
  running: { heading: string; lead: string; items: Named[]; alt: string };
  status: {
    heading: string;
    lead: string;
    missingHeading: string;
    missing: string[];
    omittedHeading: string;
    omitted: string[];
  };
  start: { heading: string; lead: string; steps: Step[] };
};

export type InstallContent = {
  documentTitle: string;
  description: string;
  heading: string;
  lead: string;
  requirements: { heading: string; items: string[] };
  compose: { heading: string; body: string; blocks: CodeBlock[]; note: string };
  source: { heading: string; body: string; blocks: CodeBlock[] };
  configuration: { heading: string; body: string } & TableContent;
  firstLogin: { heading: string; body: string; blocks: CodeBlock[] };
  webApp: { heading: string; body: string; blocks: CodeBlock[] };
};

export type ApiContent = {
  documentTitle: string;
  description: string;
  heading: string;
  lead: string;
  session: { heading: string; body: string; blocks: CodeBlock[] };
  endpoints: { heading: string; body: string } & TableContent;
  transfers: { heading: string; body: string; blocks: CodeBlock[] };
  gaps: { heading: string; body: string };
};

export type NotFoundContent = {
  documentTitle: string;
  description: string;
  heading: string;
  lead: string;
  home: string;
};

export type DocsContent = {
  titleSuffix: string;
  englishOnly: string;
};

export type SiteContent = {
  chrome: Chrome;
  docs: DocsContent;
  home: HomeContent;
  install: InstallContent;
  api: ApiContent;
  notFound: NotFoundContent;
};
