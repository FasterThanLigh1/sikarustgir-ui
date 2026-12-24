import { createApp } from "vue";
import App from "./App.vue";
import "./style.css";

const darkMode = window.matchMedia("(prefers-color-scheme: dark)");
const applyColorScheme = () =>
  document.documentElement.classList.toggle("dark", darkMode.matches);
darkMode.addEventListener("change", applyColorScheme);
applyColorScheme();

createApp(App).mount("#app");
