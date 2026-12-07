import { render } from "svelte/server";
import App from "./App.svelte";
export const renderPage = (lang: "en" | "tr") =>
  render(App, { props: { lang } });
