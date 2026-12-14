import { useEffect } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { useNav, type Page } from "../store/nav";
import { useLang } from "../store/lang";

const PAGES: Page[] = ["home", "pdf", "review", "appendix", "settings"];

/**
 * Icon khay hệ thống (Rust `tray.rs`): menu chuột phải theo ngôn ngữ app, bấm tên trang → mở thẳng trang đó.
 * Gọi một lần ở App.
 */
export function useTray() {
  const lang = useLang();
  useEffect(() => {
    if (isTauri()) invoke("tray_set_lang", { lang }).catch(() => {});
  }, [lang]);
  useEffect(() => {
    if (!isTauri()) return;
    let off: (() => void) | undefined;
    let dead = false;
    import("@tauri-apps/api/webviewWindow")
      .then(({ getCurrentWebviewWindow }) =>
        getCurrentWebviewWindow().listen<string>("vp-tray-go", (e) => {
          if (PAGES.includes(e.payload as Page)) useNav.getState().go(e.payload as Page);
        }))
      .then((u) => (dead ? u() : (off = u)))
      .catch(() => {});
    return () => {
      dead = true;
      off?.();
    };
  }, []);
}
