import { hydrate, mount } from "svelte";
import App from "./App.svelte";
import "./style.css";
import "./cinema.css";
import "@fontsource-variable/inter/wght.css";
const target = document.getElementById("app")!;
const lang = /\/tr\/?$/.test(location.pathname) ? "tr" : "en";
if (lang === "en" && !location.hash) {
  try {
    const saved = localStorage.getItem("multihear-language");
    if (
      saved === "tr" ||
      (!saved && navigator.language.toLowerCase().startsWith("tr"))
    )
      location.replace(import.meta.env.BASE_URL + "tr/");
  } catch {
    /* The language links also work without browser storage. */
  }
}
const initialTheme =
  document.documentElement.dataset.theme === "light" ? "light" : "dark";
const props = { lang, initialTheme } as const;
if (target.querySelector("main")) hydrate(App, { target, props });
else mount(App, { target, props });
