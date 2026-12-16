// The docs site is published as a project GitHub Pages subdirectory.
export const base = "/gpui-zh/html/docs/";

// Prefix a root-relative path with the deployment base. Absolute URLs,
// protocol-relative URLs, and paths that already include the base are
// returned unchanged so this helper is safe to apply more than once.
export function withBase(path) {
  if (
    !path.startsWith("/") ||
    path.startsWith("//") ||
    path.startsWith(base)
  ) {
    return path;
  }
  return `${base}${path.slice(1)}`;
}

// Remove the deployment base from a path, keeping a leading slash.
export function stripBase(pathname) {
  const path = pathname.endsWith("/") ? pathname : `${pathname}/`;
  if (path === base) return "/";
  return path.startsWith(base) ? `/${path.slice(base.length)}` : path;
}

// Normalize the current route to the same base-prefixed form used by links.
// Astro.url.pathname includes the base path in some Astro versions and not in
// others, so strip it first and add it back.
export function currentPath(pathname) {
  return withBase(stripBase(pathname));
}
