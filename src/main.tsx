import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css";

if (import.meta.env.PROD) {
  window.addEventListener("contextmenu", (e) => {
    const target = e.target as HTMLElement | null;
    if (!target?.closest(".selectable, input, textarea")) {
      e.preventDefault();
    }
  });

  window.addEventListener("keydown", (e) => {
    const key = e.key.toLowerCase();
    const ctrl = e.ctrlKey || e.metaKey;
    const blockF5 = key === "f5";
    const blockCtrl = ctrl && ["r", "p", "f", "g", "j", "u"].includes(key);
    const blockCtrlShift = ctrl && e.shiftKey && ["r", "i"].includes(key);
    if (blockF5 || blockCtrl || blockCtrlShift) {
      e.preventDefault();
    }
  });
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
