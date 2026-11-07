// Styles are imported for their side effect: Vite bundles them into the page.
declare module "*.css";

// A page read as text, for the tests that mount it.
declare module "*?raw" {
  const text: string;
  export default text;
}

// Vite's glob import, for the test that reads every file the page ships.
interface ImportMeta {
  glob(
    patterns: string | string[],
    options: { query: "?raw"; import: "default"; eager: true }
  ): Record<string, string>;
}
