import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/google-sans-flex";
import "@fontsource-variable/inter";
import { App } from "./App";
import { guardDrops } from "./shared/drop/files";
import "./hud/hud.css";

guardDrops(window);
ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
