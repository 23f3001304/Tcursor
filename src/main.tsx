import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/google-sans-flex";
import "@fontsource-variable/inter";
import { App } from "./App";
import "./hud/hud.css";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
