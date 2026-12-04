// A deferred media module installs its sheet once, ahead of the project's own theme.
export function putMediaStyle(id: string, css: string): void {
  if (document.getElementById(id)) return;
  const style = document.createElement("style");
  style.id = id;
  style.textContent = css;
  document.head.insertBefore(style, document.head.querySelector("[data-symphony-theme]"));
}
