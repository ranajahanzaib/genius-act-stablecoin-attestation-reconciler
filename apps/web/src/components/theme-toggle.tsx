"use client";

import { Moon, Sun } from "lucide-react";
import { useEffect, useState } from "react";

type Scheme = "light" | "dark";

function getSystemScheme(): Scheme {
  if (typeof window === "undefined") return "light";
  return window.matchMedia("(prefers-color-scheme: dark)").matches
    ? "dark"
    : "light";
}

function getStoredOverride(): Scheme | null {
  try {
    const val = localStorage.getItem("color-scheme");
    return val === "light" || val === "dark" ? val : null;
  } catch {
    return null;
  }
}

function applyMeta(content: "light dark" | Scheme) {
  const meta = document.querySelector('meta[name="color-scheme"]');
  if (meta) meta.setAttribute("content", content);
}

export function ThemeToggle() {
  const [rendered, setRendered] = useState<Scheme>("light");

  useEffect(() => {
    const sync = () => {
      const override = getStoredOverride();
      const active = override ?? getSystemScheme();
      setRendered(active);
      applyMeta(override ?? "light dark");
    };
    sync();

    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onSystemChange = () => {
      if (!getStoredOverride()) {
        sync();
      }
    };
    const onStorage = (e: StorageEvent) => {
      if (e.key === "color-scheme") sync();
    };
    mq.addEventListener("change", onSystemChange);
    window.addEventListener("storage", onStorage);
    return () => {
      mq.removeEventListener("change", onSystemChange);
      window.removeEventListener("storage", onStorage);
    };
  }, []);

  const toggle = () => {
    const target: Scheme = rendered === "dark" ? "light" : "dark";
    const system = getSystemScheme();
    try {
      if (target === system) {
        localStorage.removeItem("color-scheme");
        applyMeta("light dark");
      } else {
        localStorage.setItem("color-scheme", target);
        applyMeta(target);
      }
    } catch {
      applyMeta(target);
    }
    setRendered(target);
  };

  return (
    <button
      type="button"
      className="icon-button theme-toggle"
      onClick={toggle}
      aria-label={
        rendered === "dark" ? "Switch to light theme" : "Switch to dark theme"
      }
      title={
        rendered === "dark" ? "Switch to light theme" : "Switch to dark theme"
      }
    >
      {rendered === "dark" ? <Sun size={16} /> : <Moon size={16} />}
    </button>
  );
}
