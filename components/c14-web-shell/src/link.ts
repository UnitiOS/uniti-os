/** A page's link in the address of the browser: after the `#`, which is never
 *  sent, so that no identifier stands in the log of a server (F-50). */

import type { Link } from "./page";

export type Place = { link: Link; after?: string | undefined; search?: string | undefined };

export function written({ link, after, search }: Place): string {
  const parts = new URLSearchParams();
  if (link.model !== undefined) parts.set("model", link.model);
  if (link.view !== undefined) parts.set("view", link.view);
  if (link.on !== undefined) parts.set("on", link.on);
  if (link.property !== undefined) parts.set("property", link.property);
  if (after !== undefined) parts.set("after", after);
  if (search !== undefined) parts.set("search", search);
  return "#" + parts.toString().replaceAll("%2F", "/");
}

export function read(hash: string): Place | undefined {
  const parts = new URLSearchParams(hash.replace(/^#/, ""));
  const link: Link = {};
  for (const key of ["model", "view", "on", "property"] as const) {
    const value = parts.get(key);
    if (value) link[key] = value;
  }
  if ((link.model === undefined) === (link.view === undefined)) return undefined;
  const after = parts.get("after");
  const search = parts.get("search");
  return { link, ...(after ? { after } : {}), ...(search ? { search } : {}) };
}
