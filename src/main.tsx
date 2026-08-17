import React from "react";
import ReactDOM from "react-dom/client";
import "./App.css";
import SearchApp from "./search/SearchApp";
import PrefsApp from "./prefs/PrefsApp";

const isPrefs = window.location.hash.startsWith("#/prefs");

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>{isPrefs ? <PrefsApp /> : <SearchApp />}</React.StrictMode>,
);
