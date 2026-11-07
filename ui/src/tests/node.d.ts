// The one Node call the tests read files with: the font test reads the shipped faces. The
// page itself has no file access (07 C1).
declare module "node:fs" {
  export function readFileSync(path: string): Uint8Array;
}
