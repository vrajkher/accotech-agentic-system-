import React, { useState, useEffect } from "react";
import { createRoot } from "react-dom/client";
import {
  ArrowRight,
  ArrowUpRight,
  LayoutDashboard,
  BookOpen,
  Calculator,
  ClipboardCheck,
  ShieldCheck,
  Network,
  History,
  LogOut,
  Upload,
  Download,
  RefreshCw,
  FileText,
  Building2,
  Layers,
  Plus,
  Globe,
  Library,
  Workflow,
  Check,
  Inbox,
  Files,
  NotebookPen,
} from "lucide-react";
import "./style.css";
type Cred = [string, string, string];
type Fields = Record<string, string>;
type Sheet = { kind: string; reference: string; inputs: Fields };
type Template = {
  kind: string;
  title: string;
  inputs: Fields;
  owner: string;
  amount: string;
};
type Report = {
  currency: string;
  period: string;
  source: string;
  amount: string;
  findings: Fields;
  rule: string;
  owner: string;
};
type Review = {
  ticket: string;
  payload: { sheet: Sheet; report: Report };
  fingerprint: string;
  state: string;
  created: number;
  expires: number;
  note: string;
  receipt: string;
  prior: string;
};
type ChannelReply = {
  id: string;
  state: string;
  expires: number;
  intent: string;
  fingerprint: string;
  receipt?: string;
  snapshot?: {
    text: string;
    destination: Fields;
    advice: string;
    memory: string;
    report: unknown;
    references: string[];
  };
};
type Data = {
  journals: JournalData;
  documents: DocumentRow[];
  channel: { replies: ChannelReply[]; hermes: boolean; hindsight: boolean };
  profile: {
    client: string;
    company: string;
    role: string;
    currency: string;
    period: string;
  };
  ledger: string[][];
  forms: Template[];
  reviews: Review[];
  audit: [number, string, string, string, number][];
  roles: { id: string; parent: string; goal: string; excluded: boolean }[];
};
let gu = false;
const tr = (a: string, b: string) => (gu ? b : a);
const label = (s: string) =>
  s.replaceAll("_", " ").replace(/^./, (v) => v.toUpperCase());
const date = (s: number) =>
  new Date(s * 1000).toLocaleString(gu ? "gu-IN" : "en-GB", {
    dateStyle: "medium",
    timeStyle: "short",
  });
function logo() {
  return (
    <strong className="logo">
      <span>
        <Layers size={24} />
      </span>
      AccoTech
    </strong>
  );
}
function Illustration() {
  return (
    <svg className="art" viewBox="0 0 510 300" aria-hidden="true">
      <defs>
        <pattern id="dots" width="18" height="18" patternUnits="userSpaceOnUse">
          <circle cx="4" cy="4" r="1" fill="#8dc7af" opacity=".42" />
        </pattern>
      </defs>
      <rect width="510" height="300" fill="url(#dots)" />
      {[80, 40, 0].map((n, i) => (
        <g key={n} transform={"translate(0 " + n + ")"}>
          <path
            d="M60 109L236 18Q245 14 254 18L449 103Q460 109 450 115L271 204Q262 209 253 204L61 121Q50 116 60 109"
            stroke="#8bd9b7"
            fill={["#164e48", "#1f7160", "#c9f4d7"][i]}
          />
        </g>
      ))}
      <path
        d="M117 111L249 46M142 122L220 83M167 133L228 103"
        stroke="#368270"
        strokeWidth="6"
        strokeLinecap="round"
      />
      <path
        d="M219 155L266 130L303 135L376 93"
        fill="none"
        stroke="#134c45"
        strokeWidth="6"
      />
      {[
        [219, 155],
        [266, 130],
        [303, 135],
        [376, 93],
      ].map(([x, y]) => (
        <circle key={x} cx={x} cy={y} r="6" fill="#10443d" />
      ))}
    </svg>
  );
}
async function request(c: Cred, path: string, body?: unknown) {
  const response = await fetch("/v1/" + path, {
    method: body ? "POST" : "GET",
    headers: {
      "X-Scope": c[0],
      Authorization: "Bearer " + c[2],
      "Content-Type": "application/json",
    },
    body: body ? JSON.stringify(body) : undefined,
    cache: "no-store",
  });
  if (!response.ok && path === "journals/preview")
    throw Error(
      response.status === 422
        ? tr(
            "GST does not match. Check the rate, treatment and rounded component amounts.",
            "જીએસટીનો દર અને રકમ તપાસો.",
          )
        : tr(
            "Check the company, buyer, category, net, tax and invoice total.",
            "કંપની, ખરીદનાર, વર્ગ અને રકમ તપાસો.",
          ),
    );
  if (!response.ok)
    throw Error(
      (
        {
          401: "Check your scope and token.",
          403: "Access denied for this role or revision.",
          409: "Duplicate, expired or changed record. Refresh and check the original.",
          429: "The model budget is exhausted. Choose offline rules.",
          422:
            path === "plan/goal"
              ? "Check your goal, selection and provider settings. Use a fresh run ID for model calls."
              : "Check all fields, period and ledger amount against the worksheet.",
        } as Record<number, string>
      )[response.status] || "Request failed. Check the local service.",
    );
  return response.json();
}
function App() {
  const [lang, setLang] = useState(false);
  gu = lang;
  document.documentElement.lang = lang ? "gu" : "en";
  const [auth, setAuth] = useState<Cred>(),
    [file, setFile] = useState<Cred[]>([]),
    [error, fail] = useState("");
  const language = (
    <button className="plain" onClick={() => setLang(!lang)}>
      <Globe size={16} />
      {gu ? "English" : "ગુજરાતી"}
    </button>
  );
  async function login(c: Cred) {
    try {
      const { profile } = await request(c, "profile");
      setAuth([c[0], profile.role, c[2]]);
      setFile([]);
      fail("");
    } catch {
      fail("Check your workspace credentials.");
    }
  }
  if (auth)
    return (
      <Workspace
        cred={auth}
        language={language}
        exit={() => setAuth(undefined)}
      />
    );
  return (
    <main className="signin">
      <section className="intro">
        {logo()}
        <div>
          <p className="eyebrow">FINANCE / OPERATIONS</p>
          <h1>
            {tr("Financial control,", "નાણાકીય નિયંત્રણ,")}
            <br />
            {tr("in one place.", "એક જ જગ્યાએ.")}
          </h1>
        </div>
        <Illustration />
        <small>AccoTech · {tr("Local workspace", "સ્થાનિક કાર્યક્ષેત્ર")}</small>
      </section>
      <section className="access">
        {language}
        <div>
          <ShieldCheck color="#17785f" size={36} />
          <h2>{tr("Open your workspace", "તમારું કાર્યક્ષેત્ર ખોલો")}</h2>
          <p>
            {tr(
              "Use the scope and token issued for your company and accounting period.",
              "કંપની અને સમયગાળા માટે આપેલ સ્કોપ અને ટોકન વાપરો.",
            )}
          </p>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              const d = new FormData(e.currentTarget);
              login([
                String(d.get("scope")).trim(),
                "",
                String(d.get("token")).trim(),
              ]);
            }}
          >
            <label>
              Scope ID
              <input required name="scope" placeholder="Workspace identifier" />
            </label>
            <label>
              {tr("Access token", "ઍક્સેસ ટોકન")}
              <input
                type="password"
                required
                autoComplete="off"
                name="token"
                placeholder="••••••••••••"
              />
            </label>
            <button className="primary">
              {tr("Open workspace", "કાર્યક્ષેત્ર ખોલો")}
              <ArrowRight size={17} />
            </button>
          </form>
          <label className="file">
            <Upload size={16} />
            {tr("Load local credentials file", "સ્થાનિક ઓળખ ફાઇલ લોડ કરો")}
            <input
              aria-label="Credential file"
              type="file"
              accept=".json"
              onChange={async (e) => {
                try {
                  const f = e.target.files?.[0];
                  if (!f) return;
                  const rows = JSON.parse(await f.text());
                  if (
                    !Array.isArray(rows) ||
                    !rows.length ||
                    !rows.every(
                      (r) =>
                        Array.isArray(r) &&
                        r.length === 3 &&
                        r.every((v) => typeof v === "string"),
                    )
                  )
                    throw Error();
                  setFile(rows);
                  fail("");
                } catch {
                  fail("Invalid local credentials file.");
                }
              }}
            />
          </label>
          <div className="line">
            {file.map((c) => (
              <button key={c[1]} onClick={() => login(c)}>
                {label(c[1])}
              </button>
            ))}
          </div>
          <p role="alert" className="error">
            {error}
          </p>
          <small>
            {tr(
              "Credentials stay in memory until sign-out.",
              "સાઇન આઉટ સુધી ઓળખ માત્ર મેમરીમાં રહે છે.",
            )}
          </small>
        </div>
      </section>
    </main>
  );
}
function Info({ values }: { values: Fields }) {
  return (
    <dl>
      {Object.entries(values).map(([k, v]) => (
        <div key={k}>
          <dt>{label(k)}</dt>
          <dd>{String(v)}</dd>
        </div>
      ))}
    </dl>
  );
}
function Results({ r }: { r: Report }) {
  return (
    <>
      <h3>
        {tr("Calculation", "ગણતરી")} · {r.currency}
      </h3>
      <Info values={r.findings} />
      <small>
        {r.source} · {r.owner} · {r.rule}
      </small>
    </>
  );
}
function save(row: Review | JournalEntry) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(
    new Blob([JSON.stringify(row, null, 2)], { type: "application/json" }),
  );
  a.download = "AccoTech-" + ("ticket" in row ? row.ticket : row.id) + ".json";
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}
function Workspace({
  cred,
  language,
  exit,
}: {
  cred: Cred;
  language: React.ReactNode;
  exit: () => void;
}) {
  const [data, set] = useState<Data>(),
    [page, go] = useState(0),
    [error, fail] = useState(""),
    [busy, lock] = useState(false),
    [q, search] = useState(""),
    [selected, select] = useState(""),
    [edit, revise] = useState<Review>(),
    [notice, tell] = useState("");
  const api = (path: string, b?: unknown) => request(cred, path, b);
  async function refresh() {
    const [base, forms, reviews, audit, roles, channel, documents, journals] =
      await Promise.all(
        [
          "profile",
          "forms",
          "reviews",
          "audit",
          "roles",
          "channel-reviews",
          "documents",
          "journals",
        ].map((path) => api(path)),
      );
    set({
      ...base,
      forms,
      reviews,
      audit: audit.reverse(),
      roles: roles.roles,
      channel,
      documents,
      journals,
    });
  }
  async function run(fn: () => Promise<void>) {
    if (busy) return;
    lock(true);
    fail("");
    tell("");
    try {
      await fn();
    } catch (e) {
      fail((e as Error).message);
    } finally {
      lock(false);
    }
  }
  useEffect(() => {
    run(refresh);
  }, []);
  const links = [
    tr("Overview", "ઝાંખી"),
    tr("Source ledger", "મૂળ ખાતાવહી"),
    tr("Worksheets", "કાર્યપત્રકો"),
    tr("Review queue", "સમીક્ષા"),
    tr("Reports", "અહેવાલો"),
    tr("Agents", "એજન્ટો"),
    tr("Task runner", "કાર્યો"),
    tr("Memory", "મેમરી"),
    tr("Audit trail", "ઓડિટ"),
    tr("Channel replies", "ચેનલ જવાબો"),
    tr("Documents", "દસ્તાવેજો"),
    tr("Journals", "રોજમેળ"),
  ];
  const icons = [
    LayoutDashboard,
    BookOpen,
    Calculator,
    ClipboardCheck,
    FileText,
    Network,
    Workflow,
    Library,
    History,
    Inbox,
    Files,
    NotebookPen,
  ];
  function visit(i: number, id = "") {
    go(i);
    search("");
    select(id);
    fail("");
    tell("");
    revise(undefined);
  }
  if (!data)
    return (
      <div className="card">
        {error || "Loading…"} <button onClick={exit}>Sign out</button>
      </div>
    );
  const { profile: p, reviews, ledger, audit, forms, roles } = data;
  const op = p.role === "operator",
    reviewer = p.role === "reviewer";
  const money = (v: string) =>
    Number(v).toLocaleString("en-IN", {
      style: "currency",
      currency: p.currency,
    });
  const pending = reviews.filter((x) => x.state === "pending"),
    approved = reviews.filter((x) => x.state === "approved");
  const active = reviews.find((x) => x.ticket === selected);
  function list(rows: Review[]) {
    return rows.length ? (
      rows.map((r) => (
        <button
          className="record"
          key={r.ticket}
          onClick={() => visit(r.state === "approved" ? 4 : 3, r.ticket)}
        >
          <span className="symbol">
            <FileText size={18} />
          </span>
          <span>
            <strong>
              {forms.find((f) => f.kind === r.payload.sheet.kind)?.title}
            </strong>
            <small>
              {r.payload.sheet.reference} · {date(r.created)}
            </small>
          </span>
          <span className={"tag " + r.state}>{r.state}</span>
          <ArrowUpRight size={16} />
        </button>
      ))
    ) : (
      <div className="empty">
        <Inbox />
        {tr("No records here yet", "હજુ કોઈ રેકોર્ડ નથી")}
      </div>
    );
  }
  const finder = (
    <input
      type="search"
      placeholder={tr("Search records", "શોધો")}
      value={q}
      onChange={(e) => search(e.target.value)}
    />
  );
  const match = (v: unknown) =>
    JSON.stringify(v).toLowerCase().includes(q.toLowerCase());
  return (
    <div className="shell">
      <aside>
        {logo()}
        <nav>
          {links.map((v, i) => {
            const Icon = icons[i];
            return (
              <button
                key={i}
                className={page === i ? "current" : ""}
                onClick={() => visit(i)}
              >
                <Icon size={17} />
                {v}
                {i === 3 && pending.length > 0 && <b>{pending.length}</b>}
              </button>
            );
          })}
        </nav>
        <button onClick={exit}>
          <LogOut size={17} />
          {tr("Sign out", "સાઇન આઉટ")}
        </button>
      </aside>
      <main>
        <header>
          <Building2 size={18} />
          <strong>{p.company}</strong>
          <span>
            {p.client} / {p.period} / {p.currency}
          </span>
          <div className="spacer" />
          {language}
          <button aria-label="Refresh" onClick={() => run(refresh)}>
            <RefreshCw size={16} />
          </button>
          <b className="role">{p.role}</b>
        </header>
        <article>
          <div className="line">
            <h2>{links[page]}</h2>
            <div className="spacer" />
            {page === 0 && op && (
              <button className="primary" onClick={() => visit(2)}>
                <Plus size={16} />
                {tr("New worksheet", "નવું કાર્યપત્રક")}
              </button>
            )}
          </div>
          {error && (
            <p role="alert" className="error">
              {error}
            </p>
          )}
          {notice && <p role="status">{notice}</p>}
          <fieldset disabled={busy}>
            {page === 0 && (
              <>
                <div className="tiles">
                  {[ledger.length, pending.length, approved.length].map(
                    (n, i) => {
                      const k = [1, 3, 4][i],
                        Icon = icons[k];
                      return (
                        <button key={i} onClick={() => visit(k)}>
                          <span>
                            <Icon size={18} />
                            {links[k]}
                          </span>
                          <strong>{n}</strong>
                          <ArrowUpRight size={16} />
                        </button>
                      );
                    },
                  )}
                </div>
                <div className="split">
                  <section className="card">
                    <h3>{tr("Recent worksheets", "તાજેતરના કાર્યપત્રકો")}</h3>
                    {list(reviews.slice(0, 6))}
                  </section>
                  <section className="card">
                    <h3>{tr("Workspace activity", "પ્રવૃત્તિ")}</h3>
                    {audit.slice(0, 6).map(([id, , action, , at]) => (
                      <div className="event" key={id}>
                        <Check size={15} />
                        <span>
                          {label(action)}
                          <small>{date(at)}</small>
                        </span>
                      </div>
                    ))}
                    <button className="plain" onClick={() => visit(8)}>
                      {links[8]} <ArrowRight size={15} />
                    </button>
                  </section>
                </div>
              </>
            )}
            {page === 1 && (
              <div className="split">
                <section className="card">
                  {finder}
                  {ledger.filter(match).map(([ref, amount, source]) => (
                    <div className="record" key={ref}>
                      <span>
                        {ref}
                        <small>{source}</small>
                      </span>
                      <strong>{money(amount)}</strong>
                    </div>
                  ))}
                </section>
                {op && (
                  <form
                    className="card"
                    onSubmit={(e) => {
                      e.preventDefault();
                      const el = e.currentTarget,
                        body = Object.fromEntries(new FormData(el));
                      run(async () => {
                        await api("ledger", { ...body, currency: p.currency });
                        el.reset();
                        await refresh();
                        tell("Source added.");
                      });
                    }}
                  >
                    <h3>{tr("Add source row", "નવી નોંધ")}</h3>
                    {["reference", "amount", "source"].map((k) => (
                      <label key={k}>
                        {label(k)}
                        <input name={k} required />
                      </label>
                    ))}
                    <button className="primary">Add immutable row</button>
                  </form>
                )}
              </div>
            )}
            {page === 2 && (
              <WorksheetView
                key={edit?.ticket}
                data={data}
                edit={edit}
                run={run}
                api={api}
                done={async (id) => {
                  await refresh();
                  visit(3, id);
                }}
              />
            )}
            {(page === 3 || page === 4) && (
              <div className="split">
                <section className="card">
                  {finder}
                  {list(
                    (page === 3
                      ? reviews.filter((r) => r.state !== "approved")
                      : approved
                    ).filter(match),
                  )}
                </section>
                {active && (
                  <section className="card">
                    <h3>
                      {active.payload.sheet.reference} · {active.state}
                    </h3>
                    <Info values={active.payload.sheet.inputs} />
                    <Results r={active.payload.report} />
                    <p>{active.note}</p>
                    <details>
                      <summary>Evidence &amp; decision</summary>
                      <Info
                        values={{
                          ticket: active.ticket,
                          fingerprint: active.fingerprint,
                          expires: date(active.expires),
                          prior: active.prior || "—",
                          receipt: active.receipt || "—",
                        }}
                      />
                    </details>
                    {active.state === "approved" && (
                      <button className="primary" onClick={() => save(active)}>
                        <Download size={16} />
                        Export JSON
                      </button>
                    )}
                    {op && ["returned", "expired"].includes(active.state) && (
                      <button
                        onClick={() => {
                          visit(2);
                          revise(active);
                        }}
                      >
                        Revise worksheet
                      </button>
                    )}
                    {reviewer && active.state === "pending" && (
                      <form
                        key={active.ticket}
                        onSubmit={(e) => {
                          e.preventDefault();
                          const note = String(
                              new FormData(e.currentTarget).get("note"),
                            ),
                            approve =
                              (e.nativeEvent as SubmitEvent).submitter?.id ===
                              "approve";
                          run(async () => {
                            if (!approve && !note.trim())
                              throw Error(
                                "Enter a reason to return this worksheet.",
                              );
                            await api("decisions", {
                              ticket: active.ticket,
                              fingerprint: active.fingerprint,
                              approve,
                              note,
                            });
                            await refresh();
                            visit(approve ? 4 : 3, active.ticket);
                          });
                        }}
                      >
                        <label>
                          Review note
                          <input name="note" maxLength={512} />
                        </label>
                        <div className="line">
                          <button>Return</button>
                          <button id="approve" className="primary">
                            Approve local report
                          </button>
                        </div>
                      </form>
                    )}
                  </section>
                )}
              </div>
            )}
            {page === 5 && (
              <section className="card">
                <h3>
                  {roles.length} {tr("role definitions", "ભૂમિકાઓ")}
                </h3>
                {finder}
                {roles.filter(match).map((r) => (
                  <div className="record" key={r.id}>
                    <b>{r.id}</b>
                    <span>{r.goal}</span>
                    <small>
                      {r.excluded
                        ? "Excluded"
                        : ["A01", "A01.01", "A01.07"].includes(r.id)
                          ? "Index handler"
                          : ["A03", "A08", "A09", "A12"].includes(r.id)
                            ? "Ledger analysis"
                            : "Definition"}
                    </small>
                  </div>
                ))}
              </section>
            )}
            {(page === 6 || page === 7) && (
              <Tools
                key={page}
                page={page}
                api={api}
                run={run}
                op={op}
                reviewer={reviewer}
                ledger={ledger}
              />
            )}
            {page === 11 && (
              <Journals
                data={data.journals}
                profile={p}
                api={api}
                run={run}
                refresh={refresh}
              />
            )}
            {page === 10 && (
              <Documents
                rows={data.documents}
                company={p.company}
                cred={cred}
                api={api}
                run={run}
                refresh={refresh}
                tell={tell}
              />
            )}
            {page === 9 && (
              <ChannelQueue
                channel={data.channel}
                reviewer={reviewer}
                op={op}
                api={api}
                run={run}
                refresh={refresh}
                tell={tell}
              />
            )}
            {page === 8 && (
              <section className="card">
                {finder}
                {audit.filter(match).map(([id, actor, action, ev, at]) => (
                  <details key={id}>
                    <summary>
                      #{id} · {action} · {date(at)}
                    </summary>
                    <Info values={{ actor, evidence: ev }} />
                  </details>
                ))}
              </section>
            )}
          </fieldset>
        </article>
      </main>
    </div>
  );
}
type Service = {
  run: (fn: () => Promise<void>) => void;
  api: (path: string, body?: unknown) => Promise<any>;
};
function WorksheetView({
  data,
  edit,
  api,
  run,
  done,
}: Service & {
  data: Data;
  edit?: Review;
  done: (id: string) => Promise<void>;
}) {
  const { forms, profile, ledger } = data;
  const [w, set] = useState<Sheet>(
    edit?.payload.sheet || {
      kind: forms[0].kind,
      reference: "",
      inputs: { ...forms[0].inputs },
    },
  );
  const [result, show] = useState<Report>();
  const f = forms.find((v) => v.kind === w.kind)!;
  function change(v: Partial<Sheet>) {
    set({ ...w, ...v });
    show(undefined);
  }
  return (
    <div className="split">
      <form
        className="card"
        onSubmit={(e) => {
          e.preventDefault();
          run(async () => show(await api("preview", w)));
        }}
      >
        <label>
          {tr("Worksheet type", "પ્રકાર")}
          <select
            disabled={!!edit}
            value={w.kind}
            onChange={(e) => {
              const item = forms.find((v) => v.kind === e.target.value)!;
              change({ kind: item.kind, inputs: { ...item.inputs } });
            }}
          >
            {forms.map((item) => (
              <option key={item.kind} value={item.kind}>
                {item.title}
              </option>
            ))}
          </select>
        </label>
        <label>
          {tr("Source reference", "સંદર્ભ")}
          <select
            required
            disabled={!!edit}
            value={w.reference}
            onChange={(e) => change({ reference: e.target.value })}
          >
            <option value="">Choose a ledger row</option>
            {ledger.map(([k, n]) => (
              <option key={k} value={k}>
                {k} · {n} {profile.currency}
              </option>
            ))}
          </select>
        </label>
        <small>
          Example inputs use a {f.amount} {profile.currency} source row. Check
          all values before review.
        </small>
        <div className="inputs">
          {Object.entries(w.inputs).map(([k, v]) => (
            <label key={k}>
              {label(k)}
              <input
                required
                value={v}
                onChange={(e) =>
                  change({ inputs: { ...w.inputs, [k]: e.target.value } })
                }
              />
            </label>
          ))}
        </div>
        <button className="primary">
          {tr("Check worksheet", "ચકાસો")}
          <ArrowRight size={16} />
        </button>
      </form>
      <section className="card">
        <h3>
          {f.title} · {f.owner}
        </h3>
        {result ? (
          <>
            <Results r={result} />
            {profile.role === "operator" && (
              <button
                className="primary"
                onClick={() =>
                  run(async () =>
                    done(
                      (await api("reviews", { sheet: w, prior: edit?.ticket }))
                        .ticket,
                    ),
                  )
                }
              >
                {tr("Request review", "સમીક્ષા માટે મોકલો")}
              </button>
            )}
          </>
        ) : (
          <p>
            {tr(
              "Check the calculation against a source row to preview the result.",
              "પરિણામ જોવા માટે મૂળ નોંધ સાથે ગણતરી ચકાસો.",
            )}
          </p>
        )}
      </section>
    </div>
  );
}
function Tools({
  page,
  api,
  run,
  op,
  reviewer,
  ledger,
}: Service & {
  page: number;
  op: boolean;
  reviewer: boolean;
  ledger: string[][];
}) {
  const [out, show] = useState<unknown>(),
    [key, choose] = useState("");
  const act = (path: string, b?: unknown) =>
    run(async () => show(await api(path, b)));
  if (page === 6) return <Runner {...{ api, run, op, ledger }} />;
  return (
    <div className="split">
      <section className="card">
        <label>
          Fact key
          <input
            value={key}
            onChange={(e) => {
              choose(e.target.value);
              show(undefined);
            }}
          />
        </label>
        <button onClick={() => act("memory", { action: "recall", query: key })}>
          Recall
        </button>
        <button
          onClick={() => act("memory", { action: "reflect", query: key })}
        >
          Reflect
        </button>
        {reviewer && (
          <>
            <button onClick={() => act("memory", { action: "revisions", key })}>
              Revisions
            </button>
            {Array.isArray(out) &&
              out.map(
                (r) =>
                  Array.isArray(r) && (
                    <div key={r[0]}>
                      <p>
                        v{r[0]} · {r[2]} · {r[3]} · {r[4]}
                      </p>
                      {r[4] === "draft" && (
                        <button
                          onClick={() =>
                            act("memory", {
                              action: "approve",
                              key,
                              revision: r[0],
                            })
                          }
                        >
                          Approve
                        </button>
                      )}
                      {r[4] === "approved" && (
                        <button
                          onClick={() =>
                            act("memory", {
                              action: "revoke",
                              key,
                              revision: r[0],
                              erase: false,
                            })
                          }
                        >
                          Revoke
                        </button>
                      )}
                    </div>
                  ),
              )}
          </>
        )}
        {op && (
          <form
            onSubmit={(e) => {
              e.preventDefault();
              act("memory", {
                action: "propose",
                draft: {
                  key,
                  kind: "M08",
                  ...Object.fromEntries(new FormData(e.currentTarget)),
                  ttl_seconds: 86400,
                },
              });
            }}
          >
            <label>
              Correction
              <input name="summary" required />
            </label>
            <label>
              Evidence reference
              <input name="source" required />
            </label>
            <button disabled={!key}>Propose for one day</button>
          </form>
        )}
      </section>
      <section className="card">
        <h3>Result</h3>
        <pre>
          {out === undefined
            ? "Awaiting request"
            : JSON.stringify(out ?? "Saved", null, 2)}
        </pre>
      </section>
    </div>
  );
}
createRoot(document.getElementById("root")!).render(<App />);

type Plan = {
  intent: string;
  route: string;
  tasks: {
    to_agent: string;
    task_id: string;
    capability: string;
    depends_on: string[];
  }[];
};
type Meter = {
  run: string;
  model: string;
  provider: string;
  tokens: number;
  micro_usd: number;
  status: string;
};
type Job = [string, string, number, string | null];
function Runner({
  api,
  run,
  op,
  ledger,
}: Service & { op: boolean; ledger: string[][] }) {
  const [id, setId] = useState(() => crypto.randomUUID().slice(0, 12));
  const [goal, setGoal] = useState(
    "Check for duplicate sources and zero amounts",
  );
  const [models, setModels] = useState<
    { id: string; model: string; remote: boolean }[]
  >([]);
  const [provider, setProvider] = useState("offline"),
    [consent, allow] = useState(false);
  const [refs, setRefs] = useState<string[]>([]),
    [plan, preview] = useState<Plan>(),
    [rows, results] = useState<Job[]>(),
    [meter, usage] = useState<Meter[]>([]);
  const remote = models.find((m) => m.id === provider)?.remote;
  const path = "runs/" + encodeURIComponent(id);
  const reset = () => {
    preview(undefined);
    results(undefined);
    allow(false);
  };
  useEffect(() => {
    run(async () => {
      setModels(await api("providers"));
      usage(await api("model-usage"));
    });
  }, []);
  const valid = /^[a-zA-Z0-9_-]{1,80}$/.test(id);
  const resume = async () => {
    results(await api(path + "/resume", {}));
  };
  const report = rows?.find((r) => r[0] === "report")?.[3];
  const outcome = report && JSON.parse(report).analysis.report;
  return (
    <>
      <div className="split">
        <section className="card">
          <h3>{tr("Plan a read-only task", "કાર્યની યોજના બનાવો")}</h3>
          <label>
            Run ID
            <input
              value={id}
              onChange={(e) => {
                reset();
                setId(e.target.value);
              }}
            />
          </label>
          {op && (
            <>
              <label>
                {tr("Goal", "લક્ષ્ય")}
                <input
                  value={goal}
                  onChange={(e) => {
                    reset();
                    setGoal(e.target.value);
                  }}
                />
              </label>
              <small>
                Ask for a source index, ledger totals or an exception check.
              </small>
              <div className="pick">
                <b>Source rows · {refs.length} / 250</b>
                {!ledger.length && <p>Add a ledger row to get started.</p>}
                {ledger.map(([ref, amt]) => (
                  <label key={ref}>
                    <input
                      type="checkbox"
                      checked={refs.includes(ref)}
                      onChange={(e) => {
                        reset();
                        setRefs(
                          e.target.checked
                            ? [...refs, ref]
                            : refs.filter((r) => r !== ref),
                        );
                      }}
                    />
                    {ref} · {amt}
                  </label>
                ))}
              </div>
              <label>
                Goal classifier
                <select
                  value={provider}
                  onChange={(e) => {
                    reset();
                    setProvider(e.target.value);
                  }}
                >
                  {models.map((m) => (
                    <option value={m.id} key={m.id}>
                      {m.id} · {m.model}
                    </option>
                  ))}
                </select>
              </label>
              {remote ? (
                <label className="consent">
                  <input
                    type="checkbox"
                    checked={consent}
                    onChange={(e) => allow(e.target.checked)}
                  />
                  Send the goal text above and classification instructions to{" "}
                  {provider} for this request. Omit sensitive information.
                </label>
              ) : (
                <small>Local processing · No remote fallback</small>
              )}
              <div className="line actions">
                <button
                  className="primary"
                  disabled={
                    !valid ||
                    !goal.trim() ||
                    !refs.length ||
                    refs.length > 250 ||
                    (remote && !consent)
                  }
                  onClick={() =>
                    run(async () => {
                      results(undefined);
                      preview(undefined);
                      allow(false);
                      try {
                        preview(
                          await api("plan/goal", {
                            run_id: id,
                            goal,
                            input_refs: refs,
                            provider,
                            consent,
                          }),
                        );
                      } finally {
                        usage(await api("model-usage"));
                      }
                    })
                  }
                >
                  Preview plan
                </button>
                <button
                  onClick={() => {
                    reset();
                    setId(crypto.randomUUID().slice(0, 12));
                  }}
                >
                  New run
                </button>
              </div>
            </>
          )}
          <div className="line">
            <button
              disabled={!valid}
              onClick={() => run(async () => results(await api(path)))}
            >
              Status
            </button>
            {op && (
              <button disabled={!valid} onClick={() => run(resume)}>
                Resume
              </button>
            )}
          </div>
        </section>
        <section className="card">
          <h3>{tr("Execution plan", "અમલીકરણ યોજના")}</h3>
          {plan && (
            <>
              <p>
                {label(plan.intent)} · {plan.route}
              </p>
              {plan.tasks.map((t) => (
                <div className="record" key={t.task_id}>
                  <b>{t.to_agent}</b>
                  <span>
                    {label(t.capability)}
                    <small>
                      {t.depends_on.length
                        ? "After " + t.depends_on.join(", ")
                        : "Start"}
                    </small>
                  </span>
                </div>
              ))}
              <button
                className="primary"
                onClick={() =>
                  run(async () => {
                    await api("runs", plan.tasks);
                    await resume();
                  })
                }
              >
                Submit and run
              </button>
            </>
          )}
          {!plan && !rows && (
            <p>
              Preview to inspect the selected agents, dependencies and execution
              order.
            </p>
          )}
          {rows && (
            <>
              <h3 className="actions">Results</h3>
              {rows.length === 0 && <p>No tasks found.</p>}
              {outcome && (
                <>
                  <Info
                    values={{
                      currency: outcome.currency,
                      ...outcome.totals,
                      verified_by: outcome.verified_by,
                    }}
                  />
                  {outcome.review_candidates && (
                    <p>Rows to review · {outcome.review_candidates.length}</p>
                  )}
                </>
              )}
              {rows.map(([key, state, count, raw]) => (
                <details key={key}>
                  <summary>
                    {label(key)} · {state}
                  </summary>
                  <small>Attempts · {count}</small>
                  <pre>{raw && JSON.stringify(JSON.parse(raw), null, 2)}</pre>
                </details>
              ))}
            </>
          )}
        </section>
      </div>
      <section className="card">
        <h3>Model usage</h3>
        {!meter.length && (
          <small>No model calls recorded for this workspace.</small>
        )}
        {meter.map((m) => (
          <div className="record" key={m.run}>
            <span>
              {m.run}
              <small>
                {m.provider} · {m.model} · {m.status}
              </small>
            </span>
            {m.tokens} tokens · ${(m.micro_usd / 1e6).toFixed(6)} USD
          </div>
        ))}
        <small>
          Estimated charges. Reserved and uncertain calls include the full
          allowance.
        </small>
      </section>
    </>
  );
}

function ChannelQueue({
  channel,
  reviewer,
  op,
  api,
  run,
  refresh,
  tell,
}: Service & {
  channel: Data["channel"];
  reviewer: boolean;
  op: boolean;
  refresh: () => Promise<void>;
  tell: (msg: string) => void;
}) {
  return (
    <>
      <section className="card">
        <h3>OpenClaw · {tr("Reply approvals", "જવાબની મંજૂરી")}</h3>
        <p>
          Hermes {channel.hermes ? "enabled" : "off"} · Hindsight{" "}
          {channel.hindsight ? "enabled" : "off"} · Synthetic workspaces only
        </p>
        <small>
          Approval allows one collection in the bound conversation. A handoff
          receipt records collection by the plugin. It does not confirm delivery
          to a person.
        </small>
      </section>
      {!channel.replies.length && (
        <div className="empty">
          No channel requests yet. Configure a scoped binding to receive
          requests.
        </div>
      )}
      {channel.replies.map((r) => {
        const verdict = (approve: boolean) =>
          run(async () => {
            await api("channel-reviews", {
              id: r.id,
              fingerprint: r.fingerprint,
              approve,
            });
            await refresh();
          });
        return (
          <section className="card actions" key={r.id}>
            <div className="line">
              <h3>{label(r.intent)}</h3>
              <span className={"tag " + r.state}>{label(r.state)}</span>
              <small>Expires {date(r.expires)}</small>
            </div>
            <small>{r.id}</small>
            {r.snapshot && (
              <>
                <div className="split actions">
                  <div>
                    <b>Exact reply</b>
                    <p>{r.snapshot.text}</p>
                    <strong>Destination</strong>
                    <Info values={r.snapshot.destination} />
                  </div>
                  <div>
                    <b>Evidence</b>
                    <pre>{JSON.stringify(r.snapshot.report, null, 2)}</pre>
                    <p>{r.snapshot.references.join(", ")}</p>
                    <small>
                      Advice · {r.snapshot.advice} / Memory ·{" "}
                      {r.snapshot.memory}
                    </small>
                  </div>
                </div>
                {r.state === "review" && reviewer && (
                  <div className="line">
                    <button onClick={() => verdict(false)}>Reject</button>
                    <button className="primary" onClick={() => verdict(true)}>
                      Approve exact reply
                    </button>
                  </div>
                )}
                {r.receipt && <small>Plugin handoff · {r.receipt}</small>}
                {op && r.state === "handed_off" && (
                  <form
                    onSubmit={(e) => {
                      e.preventDefault();
                      const input = e.currentTarget;
                      const summary = new FormData(input).get("summary");
                      run(async () => {
                        await api("memory", {
                          action: "propose",
                          draft: {
                            kind: "M08",
                            key: "ledger-" + r.id,
                            source: r.id,
                            summary,
                            ttl_seconds: 86400,
                          },
                        });
                        input.reset();
                        tell(
                          "Draft saved. A separate reviewer can inspect revisions in Memory using key ledger-" +
                            r.id,
                        );
                      });
                    }}
                  >
                    <label>
                      Learning proposal · independent review required
                      <input name="summary" required maxLength={512} />
                    </label>
                    <button>Propose for one day</button>
                  </form>
                )}
              </>
            )}
          </section>
        );
      })}
    </>
  );
}

type DocumentRow = {
  id: string;
  filename: string;
  state: string;
  count: number;
  created: number;
};
type Extraction = {
  kind: string;
  values: Fields;
  issues: string[];
  confidence: number | null;
  evidence: Record<string, { raw: string; location: string }>;
};
type EvidenceFile = Pick<DocumentRow, "id" | "filename" | "state"> & {
  fingerprint: string;
  reviewer: string | null;
  decided: number | null;
  note: string | null;
  data: { records: Extraction[]; conforms: boolean; triples: number };
};
function journalIssue(v: Fields, company: string) {
  const sale = v.issuer?.toLowerCase() === company.toLowerCase();
  if (!v.net || !v.tax || (sale && !v.buyer))
    return tr(
      "Journals require net and tax, plus buyer for sales.",
      "બિલમાં કર પહેલાંની રકમ, કર અને વેચાણ માટે ખરીદનાર જરૂરી છે.",
    );
  if (v.buyer && (v.buyer.toLowerCase() === company.toLowerCase()) === sale)
    return tr(
      "Check the issuer and buyer against the workspace company.",
      "વિક્રેતા, ખરીદનાર અને કંપની તપાસો.",
    );
  return "";
}
function Documents({
  company,
  rows,
  cred,
  api,
  run,
  refresh,
  tell,
}: Service & {
  company: string;
  rows: DocumentRow[];
  cred: Cred;
  refresh: () => Promise<void>;
  tell: (s: string) => void;
}) {
  const [file, show] = useState<EvidenceFile>(),
    [note, reason] = useState("");
  const headers = { "X-Scope": cred[0], Authorization: "Bearer " + cred[2] };
  async function openFile(id: string) {
    show(await api("documents/" + id));
    reason("");
  }
  async function upload(input: File) {
    const response = await fetch(
      "/v1/documents?name=" + encodeURIComponent(input.name),
      {
        method: "POST",
        headers: { ...headers, "Content-Type": "application/octet-stream" },
        body: input,
      },
    );
    if (!response.ok)
      throw Error(
        (
          {
            413: tr("File exceeds 8 MB.", "ફાઇલ ૮ MB કરતાં મોટી છે."),
            429: tr(
              "Processors busy. Retry shortly.",
              "થોડી વાર પછી ફરી પ્રયાસ કરો.",
            ),
            503: tr(
              "Check the document worker and Tesseract English and Gujarati models.",
              "દસ્તાવેજ સેવા અને Tesseract ભાષાઓ તપાસો.",
            ),
          } as Record<number, string>
        )[response.status] ||
          tr(
            "Cannot read this file. Check its format, size and column headings.",
            "ફાઇલનું સ્વરૂપ, કદ અને કૉલમ તપાસો.",
          ),
      );
    const result = await response.json();
    await refresh();
    await openFile(result.id);
    if (result.duplicate)
      tell(
        tr(
          "Already imported. Showing the existing file.",
          "ફાઇલ અગાઉ ઉમેરેલી છે.",
        ),
      );
  }
  async function download(doc: EvidenceFile, asset: "graph" | "original") {
    const r = await fetch("/v1/documents/" + doc.id + "/" + asset, {
      headers,
      cache: "no-store",
    });
    if (!r.ok) throw Error(tr("Download unavailable.", "ડાઉનલોડ ઉપલબ્ધ નથી."));
    const a = document.createElement("a");
    a.href = URL.createObjectURL(await r.blob());
    a.download = asset === "original" ? doc.filename : doc.id + ".nt";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
  function decide(doc: EvidenceFile, approve: boolean) {
    run(async () => {
      await api("documents/" + doc.id, {
        fingerprint: doc.fingerprint,
        approve,
        note,
      });
      await refresh();
      await openFile(doc.id);
    });
  }
  const current =
    file && rows.find((r) => r.id === file.id)?.state === file.state
      ? file
      : undefined;
  return (
    <div className="split">
      <section className="card">
        <h3>
          {tr("Source files", "મૂળ ફાઇલો")} · {rows.length}
        </h3>
        {cred[1] === "operator" && (
          <label>
            {tr("Import document", "દસ્તાવેજ ઉમેરો")}
            <input
              type="file"
              accept=".csv,.xlsx,.pdf,.jpg,.jpeg,.png"
              onChange={(e) => {
                const input = e.target.files?.[0];
                e.target.value = "";
                if (input) run(() => upload(input));
              }}
            />
            <small>CSV · XLSX · PDF · PNG · JPEG / 8 MB</small>
          </label>
        )}
        <p>
          {tr(
            "Use one invoice or receipt per row or page. Include number, issuer, date, total and currency.",
            "દરેક પંક્તિ કે પાનામાં એક બિલ અથવા રસીદ રાખો. નંબર, વિક્રેતા, તારીખ, કુલ અને ચલણ ઉમેરો.",
          )}
        </p>
        {rows.map((r) => (
          <button
            className="record"
            key={r.id}
            onClick={() => run(() => openFile(r.id))}
          >
            <FileText size={18} />
            <span>
              {r.filename}
              <small>
                {date(r.created)} · {r.count}
              </small>
            </span>
            <span className={"tag " + r.state}>{label(r.state)}</span>
          </button>
        ))}
      </section>
      <section className="card" style={{ overflowWrap: "anywhere" }}>
        {!current ? (
          <p>
            {tr(
              "Select a file to check its evidence.",
              "પુરાવા તપાસવા ફાઇલ પસંદ કરો.",
            )}
          </p>
        ) : (
          <>
            <h3>
              {current.filename} · {label(current.state)}
            </h3>
            <small>SHA-256 · {current.id}</small>
            <p>
              SHACL {current.data.conforms ? "✓" : "×"} · {current.data.triples}{" "}
              {tr("triples", "ત્રિપુટી")}
            </p>
            <div className="actions">
              <button onClick={() => run(() => download(current, "original"))}>
                {tr("Download original", "મૂળ ફાઇલ મેળવો")}
              </button>
              {current.state === "approved" && (
                <button onClick={() => run(() => download(current, "graph"))}>
                  {tr("Export graph", "ગ્રાફ મેળવો")}
                </button>
              )}
            </div>
            {current.data.records.map((r, i) => (
              <div key={i}>
                <h3>
                  {i + 1} ·{" "}
                  {r.kind === "invoice"
                    ? tr("Invoice", "બિલ")
                    : r.kind === "receipt"
                      ? tr("Receipt", "રસીદ")
                      : tr("Unclassified", "અજ્ઞાત")}{" "}
                  {r.confidence !== null && " · OCR " + r.confidence + "/100"}
                </h3>
                {r.kind === "invoice" &&
                  current.state === "pending" &&
                  journalIssue(r.values, company) && (
                    <p role="alert">
                      {journalIssue(r.values, company)}{" "}
                      {tr(
                        "For journal use, return this file for correction before approval.",
                        "નોંધ માટે મંજૂરી પહેલાં ફાઇલ સુધારવા પરત કરો.",
                      )}
                    </p>
                  )}
                {r.issues.map((v, j) => (
                  <p role="alert" key={j}>
                    {v}
                  </p>
                ))}
                <dl>
                  {Object.entries(r.evidence).map(([k, v]) => (
                    <div key={k}>
                      <dt>{label(k)}</dt>
                      <dd>
                        {r.values[k] ?? "—"}
                        <small>
                          {v.location} · {v.raw}
                        </small>
                      </dd>
                    </div>
                  ))}
                </dl>
              </div>
            ))}
            {current.decided && (
              <p>
                {current.reviewer} · {date(current.decided)} · {current.note}
              </p>
            )}
            {cred[1] === "reviewer" &&
              ["pending", "blocked"].includes(current.state) && (
                <>
                  <p>
                    {tr(
                      "Check the original before approving this graph. Approval creates no ledger entries.",
                      "મંજૂરી પહેલાં મૂળ ફાઇલ તપાસો. મંજૂરીથી ખાતાવહીમાં નોંધ થતી નથી.",
                    )}
                  </p>
                  <label>
                    {tr("Reason for rejection", "અસ્વીકારનું કારણ")}
                    <input
                      value={note}
                      onChange={(e) => reason(e.target.value)}
                    />
                  </label>
                  <div className="actions">
                    <button
                      disabled={!note.trim()}
                      onClick={() => decide(current, false)}
                    >
                      {tr("Reject file", "નકારો")}
                    </button>
                    {current.state === "pending" && (
                      <button
                        className="primary"
                        onClick={() => decide(current, true)}
                      >
                        {tr("Approve graph", "ગ્રાફ મંજૂર કરો")}
                      </button>
                    )}
                  </div>
                </>
              )}
          </>
        )}
      </section>
    </div>
  );
}

type InvoiceSource = {
  document: string;
  item: number;
  filename: string;
  values: Fields;
};
type JournalPayload = {
  coding: {
    document: string;
    item: number;
    category: string;
    treatment: string;
    rate: number;
  };
  direction: string;
  party: string;
  number: string;
  date: string;
  net: string;
  tax: string;
  total: string;
  source: string;
  evidence: Record<string, { raw: string; location: string }>;
  lines: { ledger: string; side: string; amount: string }[];
};
type JournalEntry = {
  id: string;
  fingerprint: string;
  state: string;
  payload: JournalPayload;
  note: string | null;
  reviewer: string | null;
  decided: number | null;
};
type JournalData = { invoices: InvoiceSource[]; entries: JournalEntry[] };
function Journals({
  data,
  profile,
  api,
  run,
  refresh,
}: Service & {
  data: JournalData;
  profile: Data["profile"];
  refresh: () => Promise<void>;
}) {
  const [selection, select] = useState(""),
    [preview, setPreview] = useState<JournalPayload>(),
    [note, setNote] = useState("");
  const [category, classify] = useState("goods"),
    [treatment, treat] = useState(""),
    [rate, setRate] = useState("");
  const key = (r: InvoiceSource) => r.document + "/" + r.item;
  const invoice = data.invoices.find((r) => key(r) === selection);
  const entry = data.entries.find((e) => e.id === selection);
  const draft = entry?.payload || (invoice && preview);
  const sale =
    invoice?.values.issuer.toLowerCase() === profile.company.toLowerCase();
  function choose(id: string) {
    select(id);
    setNote("");
    setPreview(undefined);
    classify("goods");
    treat("");
    setRate("");
  }
  function decision(row: JournalEntry, approve: boolean) {
    run(async () => {
      await api("journals/" + row.id, {
        approve,
        note,
        fingerprint: row.fingerprint,
      });
      await refresh();
      setNote("");
    });
  }
  return (
    <div className="split">
      <section className="card">
        <h3>
          {tr("Unassigned invoices", "બાકી બિલો")} · {data.invoices.length}
        </h3>
        {data.invoices.length === 0 && (
          <p>
            {tr(
              "Approve an INR invoice in Documents to begin.",
              "શરૂ કરવા દસ્તાવેજોમાં INR બિલ મંજૂર કરો.",
            )}
          </p>
        )}
        {data.invoices.map((r) => (
          <button
            className="record"
            key={key(r)}
            onClick={() => choose(key(r))}
          >
            <FileText size={18} />
            <span>
              {r.values.invoice} · {r.values.issuer}
              <small>
                {r.filename} · #{r.item + 1}
              </small>
            </span>
            <b>₹{r.values.total}</b>
          </button>
        ))}
        <h3>
          {tr("Journal register", "રોજમેળ નોંધો")} · {data.entries.length}
        </h3>
        {data.entries.map((r) => (
          <button className="record" key={r.id} onClick={() => choose(r.id)}>
            <NotebookPen size={18} />
            <span>
              {r.payload.number} · {r.payload.party}
              <small>
                {r.payload.date} · ₹{r.payload.total}
              </small>
            </span>
            <span className={"tag " + r.state}>{label(r.state)}</span>
          </button>
        ))}
      </section>
      <section className="card" style={{ overflowWrap: "anywhere" }}>
        {!invoice && !entry && (
          <p>
            {tr(
              "Select an invoice or journal. Approval saves a local draft only.",
              "બિલ અથવા નોંધ પસંદ કરો. મંજૂરીથી ફક્ત સ્થાનિક ડ્રાફ્ટ સચવાશે.",
            )}
          </p>
        )}
        {invoice && (
          <>
            <h3>
              {sale
                ? tr("Credit sale", "ઉધાર વેચાણ")
                : tr("Credit purchase", "ઉધાર ખરીદી")}{" "}
              · {invoice.values.invoice}
            </h3>
            <Info values={invoice.values} />
            {profile.role === "operator" &&
              (journalIssue(invoice.values, profile.company) ? (
                <p role="alert">
                  {journalIssue(invoice.values, profile.company)}
                </p>
              ) : (
                <>
                  <label>
                    {tr("Ledger category", "ખાતાનો વર્ગ")}
                    <select
                      value={category}
                      onChange={(e) => {
                        classify(e.target.value);
                        setPreview(undefined);
                      }}
                    >
                      <option value="goods">{tr("Goods", "માલ")}</option>
                      <option value="services">{tr("Services", "સેવા")}</option>
                      {!sale && (
                        <option value="equipment">
                          {tr("Equipment", "સાધનો")}
                        </option>
                      )}
                    </select>
                  </label>
                  <label>
                    {tr("GST treatment", "જીએસટી પ્રકાર")}
                    <select
                      value={treatment}
                      onChange={(e) => {
                        treat(e.target.value);
                        setRate(e.target.value === "none" ? "0" : "");
                        setPreview(undefined);
                      }}
                    >
                      <option value="">—</option>
                      <option value="intra">CGST + SGST</option>
                      <option value="inter">IGST</option>
                      <option value="none">{tr("No GST", "કર મુક્ત")}</option>
                    </select>
                  </label>
                  {treatment && treatment !== "none" && (
                    <label>
                      {tr("Combined rate", "કુલ દર")}
                      <select
                        value={rate}
                        onChange={(e) => {
                          setRate(e.target.value);
                          setPreview(undefined);
                        }}
                      >
                        <option value="">—</option>
                        {[3, 5, 12, 18, 28, 40].map((n) => (
                          <option key={n} value={n}>
                            {n}%
                          </option>
                        ))}
                      </select>
                    </label>
                  )}
                  <button
                    disabled={!rate}
                    onClick={() =>
                      run(async () =>
                        setPreview(
                          await api("journals/preview", {
                            document: invoice.document,
                            item: invoice.item,
                            category,
                            treatment,
                            rate: Number(rate),
                          }),
                        ),
                      )
                    }
                  >
                    {tr("Check journal", "નોંધ તપાસો")}
                  </button>
                </>
              ))}
          </>
        )}
        {draft && (
          <>
            <h3>
              {label(draft.direction)} · {draft.number} · {draft.party}
            </h3>
            <small>
              {draft.date} · {draft.coding.category} · GST {draft.coding.rate}%
              · {draft.coding.treatment}
            </small>
            <dl>
              {draft.lines.map((line) => (
                <div key={line.ledger}>
                  <dt>{line.ledger}</dt>
                  <dd>
                    {line.side === "debit"
                      ? tr("Debit", "ઉધાર")
                      : tr("Credit", "જમા")}{" "}
                    ₹{line.amount}
                  </dd>
                </div>
              ))}
            </dl>
            <b>
              {tr("Debit = Credit", "ઉધાર = જમા")} · ₹{draft.total}
            </b>
            <details>
              <summary>{tr("Invoice evidence", "બિલના પુરાવા")}</summary>
              <small>{draft.source}</small>
              <Info
                values={Object.fromEntries(
                  Object.entries(draft.evidence).map(([k, v]) => [
                    k,
                    v.raw + " · " + v.location,
                  ]),
                )}
              />
            </details>
            {invoice && (
              <button
                className="primary"
                onClick={() =>
                  run(async () => {
                    const result = await api("journals", draft.coding);
                    await refresh();
                    choose(result.id);
                  })
                }
              >
                {tr("Request journal review", "સમીક્ષા માટે મોકલો")}
              </button>
            )}
          </>
        )}
        {entry && (
          <>
            <h3>{label(entry.state)}</h3>
            {entry.decided && (
              <small>
                {date(entry.decided)} · {entry.reviewer} · {entry.note}
              </small>
            )}
            {entry.state === "approved" && (
              <button onClick={() => save(entry)}>
                {tr("Export journal", "નોંધ ડાઉનલોડ કરો")}
              </button>
            )}
            {entry.state === "pending" && profile.role === "reviewer" && (
              <>
                <p>
                  {tr(
                    "Confirm the counterparty, GST treatment, input credit eligibility and accounts. No posting occurs.",
                    "પક્ષકાર, કર, ઇનપુટ ક્રેડિટ અને ખાતાં તપાસો. પોસ્ટિંગ થતું નથી.",
                  )}
                </p>
                <label>
                  {tr("Review note", "સમીક્ષા નોંધ")}
                  <input
                    value={note}
                    onChange={(e) => setNote(e.target.value)}
                  />
                </label>
                <div className="actions">
                  <button
                    disabled={!note.trim()}
                    onClick={() => decision(entry, false)}
                  >
                    {tr("Return journal", "પરત કરો")}
                  </button>
                  <button
                    className="primary"
                    onClick={() => decision(entry, true)}
                  >
                    {tr("Approve journal", "નોંધ મંજૂર કરો")}
                  </button>
                </div>
              </>
            )}
          </>
        )}
      </section>
    </div>
  );
}
