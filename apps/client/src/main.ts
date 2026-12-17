import { mount } from "svelte";

import App from "./App.svelte";
import "./app.css";
import { followSystemTheme } from "./lib/follow-system-theme";

followSystemTheme();

mount(App, { target: document.getElementById("app")! });
