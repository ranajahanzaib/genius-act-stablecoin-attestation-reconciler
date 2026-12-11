import { ThemeToggle } from "@/components/theme-toggle";
import { ArrowUpRight, FileSearch2 } from "lucide-react";
import Link from "next/link";
import { ReactNode } from "react";

type Item = { title: string; body: string; link?: string; linkLabel?: string };
export function DetailPage({
  eyebrow,
  title,
  description,
  icon,
  items,
  note,
  children,
}: {
  eyebrow: string;
  title: string;
  description: string;
  icon: ReactNode;
  items: Item[];
  note?: string;
  children?: ReactNode;
}) {
  return (
    <div className="app-shell">
      <aside className="sidebar">
        <Link className="brand" href="/">
          <span className="brand-mark">
            <span>R</span>
            <i />
          </span>
          <span className="brand-name">
            reserve<span>ledger</span>
            <small>ASSURANCE INTELLIGENCE</small>
          </span>
        </Link>
        <div className="workspace">
          <div className="workspace-icon">R</div>
          <div>
            <b>ReserveLedger workspace</b>
            <small>Workspace · Private</small>
          </div>
        </div>
        <div className="nav-caption">WORKSPACE</div>
        <nav>
          {[
            ["Overview", "/"],
            ["Reconciliations", "/reconciliations/"],
            ["Reserve assets", "/reserves/"],
            ["Filing calendar", "/filings/"],
            ["Regulatory rules", "/rules/"],
            ["Evidence library", "/evidence/"],
          ].map(([n, h]) => (
            <Link
              key={n}
              className={`nav-item ${title === n || (n === "Reconciliations" && title.toLowerCase().includes("reconciliation")) || (n === "Reserve assets" && title.includes("Reserve asset")) || (n === "Regulatory rules" && title.includes("Regulatory")) || (n === "Filing calendar" && title.includes("Filing")) || (n === "Evidence library" && title.includes("Evidence")) ? "active" : ""}`}
              href={h}
            >
              <span className="nav-symbol">◦</span>
              <span>{n}</span>
            </Link>
          ))}
        </nav>
        <div className="sidebar-bottom">
          <div className="secure">
            ◈ <span>Local workspace</span>
            <span className="live-dot" />
          </div>
          <div className="profile">
            <div className="avatar">RL</div>
            <div>
              <b>Workspace admin</b>
              <small>Local operator</small>
            </div>
          </div>
        </div>
      </aside>
      <main className="main inner-page">
        <header className="topbar">
          <div className="breadcrumbs">
            <Link href="/">Workspace</Link>
            <span className="crumb-slash">/</span>
            <b>
              {eyebrow.toLowerCase().replace(/\b\w/g, (c) => c.toUpperCase())}
            </b>
          </div>
          <div className="top-actions">
            <ThemeToggle />
            <Link className="text-arrow" href="/">
              Return to overview <ArrowUpRight size={14} />
            </Link>
          </div>
        </header>
        <div className="page-content">
          <div className="detail-intro">
            <div className="eyebrow">
              <span className="eyebrow-dot" />
              {eyebrow}
            </div>
            <h1>{title}</h1>
            <p>{description}</p>
          </div>
          {children}
          <section className="panel detail-card">
            <div style={{ display: "flex", alignItems: "center", gap: 9 }}>
              <span className="metric-icon">{icon}</span>
              <h2>What the evidence currently supports</h2>
            </div>
            {note && <div className="info-note">{note}</div>}
            {items.map((x) => (
              <article className="evidence-item" key={x.title}>
                <span>
                  <FileSearch2 size={15} />
                </span>
                <div>
                  <b>{x.title}</b>
                  <p>{x.body}</p>
                  {x.link && (
                    <a href={x.link} target="_blank" rel="noreferrer">
                      {x.linkLabel} <ArrowUpRight size={12} />
                    </a>
                  )}
                </div>
              </article>
            ))}
          </section>
          <footer>
            <span>Evidence before conclusions.</span>
            <span>
              <Link href="/rules/">Rulebook v0.1.0</Link>
            </span>
          </footer>
        </div>
      </main>
    </div>
  );
}
