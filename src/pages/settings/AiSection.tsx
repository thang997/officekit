import { memo, useEffect, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Check, Download, ExternalLink, FlaskConical, KeyRound, Plus, Save, Trash2, TriangleAlert } from "lucide-react";
import { AI_PROVIDERS, mergeAiEntries, providerOf, readAiEntries, writeAiEntries, type AiEntry } from "../../store/ai";
import { useT } from "../../store/lang";
import { confirmDialog } from "../../ui/confirm";
import { Picker } from "../../ui/Picker";
import { Spinner } from "../../ui/Loading";
import { toast } from "../../ui/toast";

/**
 * Mục "Nhà cung cấp AI" của trang Cài đặt (port từ Dev Kit). Danh sách mục ở localStorage (`store/ai.ts`), key ở kho
 * mật khẩu Windows phía Rust (`aikeys.rs`) — UI chỉ biết đã lưu hay chưa, không bao giờ đọc lại key.
 */

const errOf = (e: unknown) => (e instanceof Error ? e.message : String(e));
const openUrl = (url: string) => invoke("pdf_open_url", { url }).catch(() => {});

/** Ô key: đã lưu → nhãn + Kiểm tra + Xoá key; chưa → ô nhập mật khẩu + Kiểm tra + Lưu (+ link lấy key). */
function KeyField(p: {
  has: boolean | null; onSave: (k: string) => Promise<void>; onForget: () => Promise<void>; placeholder: string; getUrl?: string;
  /** `typed` = key đang gõ (chưa lưu), null = key đã lưu. */
  onTest: (typed: string | null) => void; testing: boolean; testDisabled?: boolean;
}) {
  const tr = useT();
  const [val, setVal] = useState("");
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState("");
  const save = async () => {
    if (!val.trim()) return;
    setBusy(true);
    setErr("");
    try {
      await p.onSave(val.trim());
      setVal("");
    } catch (e) {
      setErr(errOf(e));
    } finally {
      setBusy(false);
    }
  };
  if (p.has === null) return <Spinner />;
  return (
    <div className="st-ai-key">
      {p.has ? (
        <div className="st-row st-ai-line">
          <span className="st-inline st-ok"><KeyRound />{tr("settings.keySaved")}</span>
          <button className="small" disabled={p.testing || p.testDisabled} onClick={() => p.onTest(null)}>{p.testing ? <Spinner /> : <FlaskConical />}{tr("settings.test")}</button>
          <span className="grow" />
          <button className="small" onClick={() => void p.onForget()}><Trash2 />{tr("settings.forgetKey")}</button>
        </div>
      ) : (
        <div className="st-row st-ai-line">
          <input type="password" className="mono grow" value={val} placeholder={p.placeholder} aria-label={p.placeholder} autoComplete="off"
            onChange={(e) => setVal(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") void save(); }} />
          <button disabled={!val.trim() || p.testing || p.testDisabled} title={tr("settings.testTypedHint")} onClick={() => p.onTest(val.trim())}>
            {p.testing ? <Spinner /> : <FlaskConical />}{tr("settings.test")}
          </button>
          <button className="primary" disabled={!val.trim() || busy} onClick={() => void save()}>{busy ? <Spinner /> : <Save />}{tr("settings.saveKey")}</button>
          {p.getUrl && <button onClick={() => void openUrl(p.getUrl!)}><ExternalLink />{tr("settings.getKey")}</button>}
        </div>
      )}
      {err && <div className="error-box">{err}</div>}
    </div>
  );
}

interface ChatProbe { ok: boolean; ms: number; text: string }
interface KeyTestOut { models: number; sample: string[]; chat: ChatProbe | null }
/** Kết quả kiểm tra: dòng key (liệt kê model) + dòng model (hỏi thử một câu), hoặc lỗi. */
type TestResult = { ok: true; out: KeyTestOut; typed: boolean; model: string } | { ok: false; text: string };

const AiRow = memo(function AiRow({ e, has, onChange, onRemove, onKey }: {
  e: AiEntry; has: boolean | null; onChange: (e: AiEntry) => void; onRemove: (e: AiEntry) => void; onKey: () => void;
}) {
  const tr = useT();
  const p = providerOf(e.provider);
  const [test, setTest] = useState<TestResult | null>(null);
  const [testing, setTesting] = useState(false);
  const base = e.baseUrl?.trim() || p.base;
  const runTest = async (typed: string | null) => {
    setTesting(true);
    setTest(null);
    try {
      const out = await invoke<KeyTestOut>("ai_key_test", { id: e.id, baseUrl: base, auth: p.auth, key: typed, model: e.model?.trim() || null });
      setTest({ ok: true, out, typed: !!typed, model: e.model?.trim() ?? "" });
    } catch (err) {
      const t = errOf(err);
      setTest({ ok: false, text: t === "__NO_KEY__" ? tr("settings.testNoKey") : t });
    } finally {
      setTesting(false);
    }
  };
  return (
    <div className="st-ai">
      <div className="st-ai-head">
        <b>{p.name}</b>
        <input type="text" className="grow" value={e.label} placeholder={tr("settings.aiLabel")} aria-label={tr("settings.aiLabel")}
          onChange={(ev) => onChange({ ...e, label: ev.target.value })} />
        <button className="icon-btn" title={tr("settings.aiRemove")} aria-label={tr("settings.aiRemove")} onClick={() => onRemove(e)}><Trash2 /></button>
      </div>
      <div className="muted small">{tr(p.free)}</div>
      {e.provider === "custom" && (
        <label className="st-ai-field">
          <span className="small">{tr("settings.aiBaseUrl")}</span>
          <input type="text" className="mono" value={e.baseUrl ?? ""} placeholder="https://…/v1" onChange={(ev) => onChange({ ...e, baseUrl: ev.target.value })} />
        </label>
      )}
      <label className="st-ai-field">
        <span className="small">{tr("settings.aiModel")}</span>
        <input type="text" className="mono" value={e.model ?? ""}
          placeholder={p.example ? tr("settings.aiModelHint", { example: p.example }) : tr("settings.aiModelOptional")}
          onChange={(ev) => onChange({ ...e, model: ev.target.value })} />
      </label>
      <KeyField
        has={has}
        placeholder={tr("settings.aiKeyPlaceholder", { name: p.name })}
        getUrl={p.keyUrl}
        onTest={(typed) => void runTest(typed)}
        testing={testing}
        testDisabled={e.provider === "custom" && !base}
        onSave={async (k) => { await invoke("ai_key_save", { id: e.id, key: k }); setTest(null); onKey(); }}
        onForget={async () => {
          if (!(await confirmDialog({ title: tr("settings.forgetTitle", { name: p.name }), message: tr("settings.forgetAi"), confirmLabel: tr("settings.forgetKey"), danger: true }))) return;
          await invoke("ai_key_forget", { id: e.id }).catch(() => {});
          setTest(null);
          onKey();
        }}
      />
      {test && (
        <div className="st-ai-test" aria-live="polite">
          {test.ok ? (
            <>
              <div className="st-ai-ok"><Check />{tr("settings.testKeyOk", { n: test.out.models })}{test.out.sample.length ? ` — ${test.out.sample.join(", ")}…` : ""}{test.typed ? ` ${tr("settings.testNotSaved")}` : ""}</div>
              {test.out.chat ? (
                test.out.chat.ok
                  ? <div className="st-ai-ok"><Check />{tr("settings.testChatOk", { model: test.model, reply: test.out.chat.text, ms: test.out.chat.ms })}</div>
                  : <div className="st-ai-bad"><TriangleAlert />{tr("settings.testChatFail", { model: test.model, error: test.out.chat.text })}</div>
              ) : <div className="muted">{tr("settings.testNoModel")}</div>}
            </>
          ) : <div className="st-ai-bad"><TriangleAlert />{tr("settings.testKeyFail", { error: test.text })}</div>}
        </div>
      )}
    </div>
  );
});

export function AiSection() {
  const tr = useT();
  const [list, setList] = useState<AiEntry[]>(readAiEntries);
  const [has, setHas] = useState<boolean[] | null>(null);
  const [importing, setImporting] = useState(false);
  const [msg, setMsg] = useState<{ kind: "ok" | "info" | "bad"; text: ReactNode } | null>(null);
  const refreshHas = (l: AiEntry[]) => void invoke<boolean[]>("ai_key_has", { ids: l.map((x) => x.id) }).then(setHas, () => setHas([]));
  useEffect(() => refreshHas(readAiEntries()), []);
  const save = (l: AiEntry[]) => { setList(l); writeAiEntries(l); };
  const add = (provider: string) => {
    const e: AiEntry = { id: `${provider}-${Math.random().toString(36).slice(2, 8)}`, provider, label: "" };
    const l = [...list, e];
    save(l);
    refreshHas(l);
  };
  const remove = async (e: AiEntry) => {
    const name = e.label || providerOf(e.provider).name;
    if (!(await confirmDialog({ title: tr("settings.aiRemoveTitle"), message: tr("settings.aiRemoveConfirm", { name }), confirmLabel: tr("settings.aiRemove"), danger: true }))) return;
    await invoke("ai_key_forget", { id: e.id }).catch(() => {});
    const l = readAiEntries().filter((x) => x.id !== e.id);
    save(l);
    refreshHas(l);
    toast(tr("settings.aiRemoved", { name }));
  };
  const importDevkit = async () => {
    setImporting(true);
    setMsg(null);
    try {
      const cur = readAiEntries();
      const got = await invoke<AiEntry[]>("ai_import_devkit", { existing: cur.map((x) => x.id) });
      if (got.length) {
        const l = mergeAiEntries(cur, got.map((g) => ({ id: g.id, provider: g.provider, label: "" })));
        save(l);
        refreshHas(l);
        setMsg({ kind: "ok", text: tr("settings.aiImported", { count: got.length }) });
      } else {
        setMsg({ kind: "info", text: tr("settings.aiImportNone") });
      }
    } catch (e) {
      setMsg({ kind: "bad", text: tr("settings.aiImportFail", { error: errOf(e) }) });
    } finally {
      setImporting(false);
    }
  };
  return (
    <>
      <div className="st-ai-list">
        {list.map((e, i) => (
          <AiRow key={e.id} e={e} has={has ? !!has[i] : null} onChange={(x) => save(list.map((y) => (y.id === x.id ? x : y)))} onRemove={remove} onKey={() => refreshHas(list)} />
        ))}
        {list.length === 0 && <div className="muted small">{tr("settings.aiEmpty")}</div>}
      </div>
      <div className="st-row st-ai-actions">
        <Picker
          fit
          label={<span className="picker-label"><Plus />{tr("settings.aiAdd")}</span>}
          items={AI_PROVIDERS.map((p) => ({ id: p.id, label: p.name, hint: tr(p.free).split(" — ")[0] }))}
          onPick={add}
        />
        <button disabled={importing} title={tr("settings.aiImportHint")} onClick={() => void importDevkit()}>
          {importing ? <Spinner /> : <Download />}{tr("settings.aiImport")}
        </button>
      </div>
      {msg && <div className={`banner ${msg.kind} st-banner`}>{msg.text}</div>}
      <div className="muted small st-ai-note"><KeyRound />{tr("settings.keyStorage")}</div>
    </>
  );
}
