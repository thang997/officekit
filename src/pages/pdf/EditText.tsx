import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { PenLine, Save, Undo2, X } from "lucide-react";
import { Spinner } from "../../ui/Loading";
import { pdfApi, type TextEdit, type TextLine } from "./api";
import type { viewerLib } from "./pdfjs";
import { useT } from "../../store/lang";

/**
 * "Sửa chữ" = sửa từng dòng chữ có sẵn trong PDF, giống Acrobat (bản đầu). Phần nặng ở Rust (`src-tauri/src/pdftext.rs`,
 * PDFium): đọc dòng của từng trang, áp danh sách dòng đã sửa lên file gốc → file tạm để xem trước; Lưu = áp lại ra file
 * mới người dùng chọn. Lớp phủ này chỉ vẽ khung quanh các dòng (rê chuột) và ô gõ đặt đúng chỗ dòng khi bấm vào.
 */

type Viewer = InstanceType<typeof viewerLib.PDFViewer>;
interface PageViewLike {
  div: HTMLDivElement;
  /** scale = px màn hình cho 1 pt; rotation = góc xoay trang đang hiện (file /Rotate + người dùng bấm "Xoay trang"). */
  viewport: {
    scale: number; rotation: number;
    convertToViewportPoint(x: number, y: number): number[]; convertToPdfPoint(x: number, y: number): number[];
  };
}
const pageView = (v: Viewer, n: number) => (v as unknown as { getPageView(i: number): PageViewLike | undefined }).getPageView(n - 1);

/**
 * Dòng đang sửa: trang (1-based) + dòng + chữ đang gõ + chỗ bấm = khoảng cách (px màn hình) từ đầu dòng theo chiều chữ
 * (không có = mở bằng phím). Đo theo chiều chữ nên đúng cả khi trang đang xoay.
 */
interface Editing { page: number; line: TextLine; value: string; at?: number }

/** Đệm trái + viền của ô gõ (pdf.css .pdf-edit-input: padding 3px, viền 1.5px). */
const INPUT_INSET = 4.5;

const norm = (s: string) => s.normalize("NFC").split(/\s+/).filter(Boolean).join(" ");

/** Vị trí ký tự gần chỗ bấm nhất (đo bằng canvas theo phông của ô gõ) — để con trỏ nằm đúng chỗ, không chọn cả dòng. */
function caretAt(el: HTMLInputElement, at: number): number {
  const cs = getComputedStyle(el);
  const ctx = document.createElement("canvas").getContext("2d");
  if (!ctx) return el.value.length;
  ctx.font = `${cs.fontStyle} ${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`;
  const x = at + el.scrollLeft;
  let best = 0;
  let bestD = Infinity;
  for (let i = 0; i <= el.value.length; i++) {
    const d = Math.abs(ctx.measureText(el.value.slice(0, i)).width - x);
    if (d < bestD) { bestD = d; best = i; }
  }
  return best;
}

/** Dòng này có phải dòng đã sửa không: cùng trang, cùng chữ mới, cùng hàng (lệch dưới nửa cỡ chữ). */
const isEdited = (edits: TextEdit[], page: number, line: TextLine) =>
  edits.some((e) => e.page === page - 1 && norm(e.text) === line.text && Math.abs(e.rect[1] - line.rect[1]) < Math.max(2, line.size / 2));

/** Các trang đang hiện (một phần) trong khung cuộn. */
function visiblePages(scroll: HTMLElement): number[] {
  const box = scroll.getBoundingClientRect();
  const out: number[] = [];
  for (const el of scroll.querySelectorAll<HTMLElement>(".page[data-page-number]")) {
    const r = el.getBoundingClientRect();
    if (r.bottom >= box.top && r.top <= box.bottom) out.push(Number(el.dataset.pageNumber));
  }
  return out;
}

export function EditLayer({ scroll, viewer, source, version, busy, edits, onEdit }: {
  scroll: HTMLElement;
  /** Các dòng đã sửa (đánh dấu trên trang để người dùng không phải nhớ). */
  edits: TextEdit[];
  viewer: Viewer;
  /** File đang hiện (file gốc hoặc file tạm xem trước) — đổi thì đọc lại dòng. */
  source: string;
  /** Tăng khi zoom / xoay / vẽ lại → tính lại vị trí. */
  version: number;
  busy: boolean;
  /** Người dùng gõ xong một dòng (trang 1-based). */
  onEdit: (page: number, line: TextLine, text: string) => void;
}) {
  const tr = useT();
  const layer = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const [, setTick] = useState(0);
  const [editing, setEditing] = useState<Editing | null>(null);
  const [loadErr, setLoadErr] = useState("");
  /** Dòng của từng trang theo file đang hiện: mảng = đã đọc, "loading" = đang đọc. */
  const cache = useRef(new Map<number, TextLine[] | "loading">());
  const cacheSrc = useRef(source);
  if (cacheSrc.current !== source) {
    cacheSrc.current = source;
    cache.current = new Map();
  }

  // Cuộn / đổi cỡ → vẽ lại vị trí khung + đọc dòng của trang mới hiện (gộp theo khung hình).
  useEffect(() => {
    let raf = 0;
    const kick = () => { cancelAnimationFrame(raf); raf = requestAnimationFrame(() => setTick((x) => x + 1)); };
    scroll.addEventListener("scroll", kick, { passive: true });
    const ro = new ResizeObserver(kick);
    ro.observe(scroll);
    return () => { cancelAnimationFrame(raf); scroll.removeEventListener("scroll", kick); ro.disconnect(); };
  }, [scroll]);
  useLayoutEffect(() => { setTick((x) => x + 1); }, [version, source]);

  const pages = visiblePages(scroll);
  useEffect(() => {
    for (const n of pages) {
      if (cache.current.has(n)) continue;
      const src = source;
      const map = cache.current;
      map.set(n, "loading");
      pdfApi.textLines(src, n - 1)
        .then((lines) => { if (cacheSrc.current === src) { map.set(n, lines); setTick((x) => x + 1); } })
        .catch((e) => { if (cacheSrc.current === src) { map.set(n, []); setLoadErr(String(e)); } });
    }
  });

  // Mở ô gõ: con trỏ đặt đúng chỗ bấm (mở bằng phím → cuối dòng). Không chọn cả dòng — gõ một phím sẽ mất cả dòng.
  useEffect(() => {
    if (!editing) return;
    const x = editing.at;
    requestAnimationFrame(() => {
      const el = input.current;
      if (!el) return;
      // preventScroll: lớp phủ là overflow:hidden — focus mặc định sẽ cuộn lớp phủ làm lệch mọi khung khỏi chữ.
      el.focus({ preventScroll: true });
      const i = x === undefined ? el.value.length : caretAt(el, x);
      el.setSelectionRange(i, i);
    });
  }, [editing?.line]);

  const host = layer.current?.getBoundingClientRect();
  const box = (n: number, rect: TextLine["rect"]) => {
    const pv = pageView(viewer, n);
    if (!pv || !host) return null;
    const pr = pv.div.getBoundingClientRect();
    const vp = pv.viewport;
    const ox = pr.left - host.left + pv.div.clientLeft;
    const oy = pr.top - host.top + pv.div.clientTop;
    const [x1, y1] = vp.convertToViewportPoint(rect[0], rect[1]);
    const [x2, y2] = vp.convertToViewportPoint(rect[2], rect[3]);
    // Điểm đầu dòng (giữa chiều cao) — gốc của ô gõ; trang xoay thì ô gõ xoay quanh điểm này theo chiều chữ.
    const [sx, sy] = vp.convertToViewportPoint(rect[0], (rect[1] + rect[3]) / 2);
    return {
      left: ox + Math.min(x1, x2),
      top: oy + Math.min(y1, y2),
      width: Math.abs(x2 - x1),
      height: Math.abs(y2 - y1),
      startX: ox + sx,
      startY: oy + sy,
      /** px trên màn hình cho 1 pt của trang — lấy từ mức zoom, không từ bề ngang khung (trang xoay thì khung dựng đứng). */
      k: vp.scale,
      rot: ((vp.rotation % 360) + 360) % 360,
      /** Chỗ bấm (tọa độ màn hình) → khoảng cách từ đầu dòng theo chiều chữ, px. */
      along: (cx: number, cy: number) => (vp.convertToPdfPoint(cx - pr.left - pv.div.clientLeft, cy - pr.top - pv.div.clientTop)[0] - rect[0]) * vp.scale,
    };
  };

  const commit = useCallback(() => {
    const e = editing;
    if (!e) return;
    setEditing(null);
    if (norm(e.value) !== norm(e.line.text)) onEdit(e.page, e.line, e.value);
  }, [editing, onEdit]);

  // Lăn chuột trên khung dòng (đang bắt chuột) vẫn cuộn trang.
  const onWheel = (e: React.WheelEvent) => { if (!e.ctrlKey) scroll.scrollBy({ top: e.deltaY, left: e.deltaX }); };

  return (
    <div ref={layer} className={`pdf-edit-layer ${busy ? "busy" : ""}`} onWheel={onWheel}>
      {pages.flatMap((n) => {
        const lines = cache.current.get(n);
        if (!Array.isArray(lines)) return [];
        return lines.map((line, i) => {
          if (editing && editing.page === n && editing.line === line) return null;
          const b = box(n, line.rect);
          if (!b) return null;
          const done = isEdited(edits, n, line);
          // Khung nới ra một chút cho dễ bấm (dòng chữ nhỏ). detail = 0 → bấm bằng phím (Enter/Space).
          return (
            <button key={`${n}-${i}`} type="button" className={`pdf-edit-line ${done ? "edited" : ""}`}
              title={tr(done ? "pedit.lineEditedTitle" : "pedit.lineTitle")}
              style={{ left: b.left - 2, top: b.top - 2, width: b.width + 4, height: b.height + 4 }}
              disabled={busy}
              onClick={(e) => setEditing({ page: n, line, value: line.text, at: e.detail ? b.along(e.clientX, e.clientY) : undefined })}
              aria-label={tr(done ? "pedit.lineEdited" : "pedit.lineLabel", { text: line.text })} />
          );
        });
      })}
      {editing && (() => {
        const b = box(editing.page, editing.line.rect);
        if (!b) return null;
        const l = editing.line;
        const px = Math.max(8, l.size * b.k);
        const h = px * 1.4;
        return (
          <input
            ref={input}
            className="pdf-edit-input"
            value={editing.value}
            aria-label={tr("pedit.inputLabel")}
            spellCheck={false}
            style={{
              // Đặt theo điểm đầu dòng rồi xoay đúng góc trang → chữ trong ô cùng cỡ, cùng chiều với chữ trên trang.
              // translateX lùi phần đệm + viền để chữ trong ô bắt đầu đúng chỗ chữ gốc.
              left: b.startX, top: b.startY - h / 2, height: h,
              minWidth: (l.rect[2] - l.rect[0]) * b.k + 8,
              transform: `rotate(${b.rot}deg) translateX(${-INPUT_INSET}px)`, transformOrigin: "0 50%",
              fontSize: px, fontWeight: l.bold ? 700 : 400, fontStyle: l.italic ? "italic" : "normal",
              fontFamily: l.serif ? '"Times New Roman", Times, serif' : "Arial, Helvetica, sans-serif",
            }}
            onChange={(e) => setEditing({ ...editing, value: e.target.value })}
            onKeyDown={(e) => {
              if (e.key === "Enter") { e.preventDefault(); commit(); }
              else if (e.key === "Escape") { e.preventDefault(); setEditing(null); }
            }}
            onBlur={commit}
          />
        );
      })()}
      {loadErr && <div className="pdf-edit-err banner bad">{tr("pedit.readFailed", { error: loadErr })}</div>}
    </div>
  );
}

/** Thanh công cụ của chế độ Sửa chữ (dưới thanh trên cùng). */
export function EditBar({ count, busy, onUndo, onSave, onClose }: {
  count: number;
  busy: string;
  onUndo: () => void;
  onSave: () => void;
  onClose: () => void;
}) {
  const tr = useT();
  const onKey = useCallback((e: KeyboardEvent) => {
    if (!((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z") || (e.target as HTMLElement)?.closest?.("input, textarea")) return;
    e.preventDefault();
    // Như nút Hoàn tác: chưa sửa dòng nào / đang chạy thì không làm gì.
    if (count && !busy) onUndo();
  }, [onUndo, count, busy]);
  useEffect(() => { window.addEventListener("keydown", onKey); return () => window.removeEventListener("keydown", onKey); }, [onKey]);
  // Tên chế độ đã nằm ở nút "Sửa chữ" đang bật trên thanh trên → thanh này chỉ hướng dẫn + trạng thái + nút.
  return (
    <div className="pdf-edit-bar" role="toolbar" aria-label={tr("pedit.title")}>
      <span className="pdf-edit-keys" title={tr("pedit.keys")}><PenLine /><span className="ellipsis">{tr("pedit.keys")}</span></span>
      {busy ? <span className="muted small pdf-redact-busy"><Spinner />{busy}</span>
        : <span className="muted small pdf-edit-count">{count ? tr("pedit.count", { count }) : tr("pedit.none")}</span>}
      <button className="ghost small" title={tr("pedit.undoTitle")} disabled={!count || !!busy} onClick={onUndo}><Undo2 />{tr("pedit.undo")}</button>
      <button className="primary" disabled={!count || !!busy} onClick={onSave} title={tr("pedit.saveTitle")}><Save />{tr("pedit.save")}</button>
      <button className="ghost small" title={tr("pedit.exit")} disabled={!!busy} onClick={onClose}><X />{tr("pedit.exitShort")}</button>
    </div>
  );
}
