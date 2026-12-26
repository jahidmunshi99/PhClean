export type LicenseList = { works: { name: string; version: string; license: string; texts: number[] }[]; texts: string[] }
export function licenses(): LicenseList
