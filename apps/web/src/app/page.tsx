"use client";

import { ThemeToggle } from "@/components/theme-toggle";
import {
  Activity,
  ArrowUpRight,
  Bell,
  BookOpenCheck,
  Boxes,
  ChevronDown,
  CircleDollarSign,
  Clock3,
  FileCheck2,
  Fingerprint,
  GitCompareArrows,
  Layers3,
  LockKeyhole,
  Search,
  ShieldCheck,
  ShieldQuestion,
  Sparkles,
  WalletCards,
} from "lucide-react";
import Link from "next/link";
import { useState } from "react";

type DatasetMode = "sample-2026-01" | "empty";

const nav = [
  { label: "Overview", href: "/", icon: Layers3 },
  {
    label: "Reconciliations",
    href: "/reconciliations/",
    icon: GitCompareArrows,
    badge: "2",
  },
  { label: "Reserve assets", href: "/reserves/", icon: CircleDollarSign },
  { label: "Filing calendar", href: "/filings/", icon: Clock3 },
  { label: "Regulatory rules", href: "/rules/", icon: BookOpenCheck },
  { label: "Evidence library", href: "/evidence/", icon: FileCheck2 },
];

const emptySources = [
  {
    name: "Circle transparency",
    detail: "Monthly assurance · source page reachable",
    state: "Available",
    color: "mint",
    icon: "C",
    verified: "Source page · Dec 9",
  },
  {
    name: "Tether transparency",
    detail: "Quarterly reserves · source page reachable",
    state: "Available",
    color: "blue",
    icon: "T",
    verified: "Source page · Dec 9",
  },
  {
    name: "SEC N-MFP · USDXX",
    detail: "Series S000077205 · holdings sync needed",
    state: "Not synced",
    color: "violet",
    icon: "S",
    verified: "—",
  },
  {
    name: "Ethereum archive RPC",
    detail: "Historical snapshots · endpoint not configured",
    state: "Setup needed",
    color: "amber",
    icon: "Ξ",
    verified: "—",
  },
];

const sampleSources = [
  {
    name: "Circle transparency",
    detail: "Monthly USDC attestation · as-of 2026-01-31 (sample)",
    state: "Verified",
    color: "mint",
    icon: "C",
    verified: "SHA-256 · 2026-01-31",
  },
  {
    name: "Tether transparency",
    detail: "Quarterly reserves · Q4 2025 cadence preserved",
    state: "Available",
    color: "blue",
    icon: "T",
    verified: "Source page · 2025-12-31",
  },
  {
    name: "SEC N-MFP · USDXX",
    detail: "Series S000077205 · CIK 0000844779 (sample)",
    state: "Synced",
    color: "violet",
    icon: "S",
    verified: "Parsed · 2026-01-31",
  },
  {
    name: "Ethereum archive RPC",
    detail: "Block 21,748,912 · totalSupply() snapshot (sample)",
    state: "Synced",
    color: "amber",
    icon: "Ξ",
    verified: "Block · 2026-01-31",
  },
];

const sampleObligations = [
  {
    title: "USDC monthly reserve attestation",
    detail: "Scope: issuer-usdc · As-of 2026-01-31",
    badge: "Verified",
    good: true,
  },
  {
    title: "SEC Form N-MFP · Series S000077205",
    detail: "CIK 0000844779 · Holdings manifest parsed",
    badge: "Synced",
    good: true,
  },
  {
    title: "Q1 Tether reserve statement",
    detail: "Quarterly cadence · Due 2026-03-31",
    badge: "Scheduled",
    good: false,
  },
];

function Sidebar({ isSample }: { isSample: boolean }) {
  const activeSources = isSample ? sampleSources : emptySources;
  return (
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
        <ChevronDown size={15} />
      </div>
      <div className="nav-caption">WORKSPACE</div>
      <nav>
        {nav.map(({ label, href, icon: Icon, badge }) => (
          <Link
            key={label}
            className={`nav-item ${href === "/" ? "active" : ""}`}
            href={href}
          >
            <Icon size={17} strokeWidth={1.8} />
            <span>{label}</span>
            {badge && <em>{badge}</em>}
          </Link>
        ))}
      </nav>
      <div className="nav-caption sources-caption">
        CONNECTED SOURCES <span>04</span>
      </div>
      <div className="side-sources">
        {activeSources.map((s) => (
          <div className="side-source" key={s.name}>
            <span className={`source-dot ${s.color}`} />
            <span>{s.name}</span>
            <span
              className={`tiny-state ${
                s.state === "Available" ||
                s.state === "Verified" ||
                s.state === "Synced"
                  ? "good"
                  : ""
              }`}
            >
              {s.state === "Available" ||
              s.state === "Verified" ||
              s.state === "Synced"
                ? "●"
                : "○"}
            </span>
          </div>
        ))}
      </div>
      <div className="sidebar-bottom">
        <div className="secure">
          <LockKeyhole size={14} />
          <span>Local workspace</span>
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
  );
}

function Metric({
  title,
  icon: Icon,
  value,
  unit,
  label,
  foot,
  accent,
}: {
  title: string;
  icon: typeof Activity;
  value: string;
  unit: string;
  label: string;
  foot: string;
  accent: string;
}) {
  return (
    <div className="metric">
      <div className="metric-top">
        <span>{title}</span>
        <span className="metric-icon">
          <Icon size={16} />
        </span>
      </div>
      <div className="metric-value">
        {value}
        <span className="metric-unit"> {unit}</span>
      </div>
      <div className="metric-foot">
        <span className={`status-pip ${accent}`} />
        {label}
        <span className="metric-sep">·</span>
        {foot}
      </div>
    </div>
  );
}

export default function Home() {
  const [mode, setMode] = useState<DatasetMode>("sample-2026-01");
  const isSample = mode === "sample-2026-01";
  const activeSources = isSample ? sampleSources : emptySources;

  return (
    <div className="app-shell">
      <Sidebar isSample={isSample} />
      <main className="main">
        <header className="topbar">
          <div className="breadcrumbs">
            <span>Workspace</span>
            <span className="crumb-slash">/</span>
            <b>Overview</b>
          </div>
          <div className="top-actions">
            <div className="search-btn" aria-hidden="true">
              <Search size={15} />
              <span>Search evidence</span>
              <kbd>⌘ K</kbd>
            </div>
            <ThemeToggle />
            <span className="icon-button" aria-hidden="true">
              <Bell size={17} />
              <i />
            </span>
            <span className="top-divider" />
            <label className="period" aria-label="Reporting period">
              Reporting period
              <select
                className="period-select"
                value={mode}
                onChange={(e) => setMode(e.target.value as DatasetMode)}
              >
                <option value="sample-2026-01">Sample · Jan 31, 2026</option>
                <option value="empty">Empty · Unsynced</option>
              </select>
              <ChevronDown size={14} />
            </label>
          </div>
        </header>
        <div className="page-content">
          <div className="eyebrow">
            <span className="eyebrow-dot" />
            ASSURANCE WORKSPACE <span className="eyebrow-divider">/</span>{" "}
            {isSample ? "JANUARY 2026 (SAMPLE)" : "DECEMBER 2026"}
          </div>
          <div className="hero-row">
            <div>
              <h1>
                Evidence before conclusions<span className="wave">.</span>
              </h1>
              <p className="hero-subtitle">
                Independent reserve reconciliation, traceable to the source.
              </p>
            </div>
            <Link
              className="primary-button"
              href="/reconciliations/"
              aria-label="Create a reconciliation"
            >
              <GitCompareArrows size={16} /> New reconciliation <span>⌘ ↵</span>
            </Link>
          </div>
          <div className="notice">
            <div className="notice-icon">
              {isSample ? (
                <ShieldCheck size={17} />
              ) : (
                <ShieldQuestion size={17} />
              )}
            </div>
            <div className="notice-copy">
              <b>
                {isSample
                  ? "Sample assurance snapshot active — Jan 31, 2026 (USDC)"
                  : "Financial conclusions are waiting on source synchronization"}
              </b>
              <span>
                {isSample
                  ? "Representative sample attestation and N-MFP inputs are loaded for demonstration. Run pnpm sync for live SEC data."
                  : "No reserve or supply figures are shown until source documents and historical chain data are ingested and validated."}
              </span>
            </div>
            <Link href="/evidence/">
              Review source status <ArrowUpRight size={14} />
            </Link>
          </div>
          <section className="metrics-grid">
            <Metric
              title="Reported liabilities"
              icon={WalletCards}
              value={isSample ? "$45.198B" : "—"}
              unit="USD"
              label={isSample ? "45,198,500,000.5000" : "Evidence required"}
              foot="Issuer attestation"
              accent={isSample ? "green" : "amber"}
            />
            <Metric
              title="Reported reserves"
              icon={CircleDollarSign}
              value={isSample ? "$45.200B" : "—"}
              unit="USD"
              label={isSample ? "45,200,000,000.0000" : "Evidence required"}
              foot="Issuer attestation"
              accent={isSample ? "green" : "amber"}
            />
            <Metric
              title="Observed supply"
              icon={Boxes}
              value={isSample ? "$45.198B" : "—"}
              unit="USDC"
              label={isSample ? "Block 21,748,912" : "RPC not configured"}
              foot="Ethereum · archive"
              accent={isSample ? "blue" : "slate"}
            />
            <Metric
              title="Reconciled surplus"
              icon={ShieldCheck}
              value={isSample ? "+$1.50M" : "—"}
              unit="USD"
              label={isSample ? "+1,499,999.5000 exact" : "Cannot evaluate"}
              foot="Scope-matched"
              accent={isSample ? "green" : "slate"}
            />
          </section>
          <div className="content-grid">
            <section className="panel reconciliation-panel">
              <div className="panel-heading">
                <div>
                  <div className="section-kicker">RECONCILIATION MONITOR</div>
                  <h2>Evidence coverage</h2>
                </div>
                <Link className="subtle-button" href="/reconciliations/">
                  View reconciliations <ArrowUpRight size={14} />
                </Link>
              </div>
              <div className="monitor">
                <div
                  className={`monitor-ring ${isSample ? "is-complete" : ""}`}
                >
                  <div className="ring-inner">
                    <span>{isSample ? "6" : "—"}</span>
                    <small>OF 6 CHECKS</small>
                  </div>
                </div>
                <div className="monitor-copy">
                  <b>
                    {isSample
                      ? "Scope & date checks passed (sample)"
                      : "Awaiting first verified run"}
                  </b>
                  <p>
                    {isSample
                      ? "Reserves and liabilities share scope issuer-usdc and as-of date 2026-01-31. Exact arithmetic reports a surplus of $1,499,999.5000."
                      : "A reconciliation needs time-aligned issuer liabilities, reserve evidence, and chain observations. Missing inputs stay unknown."}
                  </p>
                  <Link href="/reconciliations/">
                    {isSample
                      ? "Open reconciliation workbench"
                      : "See required inputs"}{" "}
                    <ArrowUpRight size={13} />
                  </Link>
                </div>
              </div>
              <div className="checks-row">
                <div>
                  <span
                    className={`check-icon ${
                      isSample ? "green-text" : "amber-text"
                    }`}
                  >
                    <Clock3 size={15} />
                  </span>
                  <span>
                    <b>Temporal alignment</b>
                    <small>
                      {isSample
                        ? "As-of 2026-01-31 matched"
                        : "Requires dated source records"}
                    </small>
                  </span>
                </div>
                <div>
                  <span className="check-icon blue-text">
                    <GitCompareArrows size={15} />
                  </span>
                  <span>
                    <b>Scope comparability</b>
                    <small>
                      {isSample
                        ? "issuer-usdc ↔ issuer-usdc"
                        : "Issuer scope ↔ chain scope"}
                    </small>
                  </span>
                </div>
                <div>
                  <span className="check-icon violet-text">
                    <Fingerprint size={15} />
                  </span>
                  <span>
                    <b>Evidence integrity</b>
                    <small>
                      {isSample
                        ? "SHA-256 manifest recorded"
                        : "Checksums not yet recorded"}
                    </small>
                  </span>
                </div>
              </div>
            </section>
            <section className="panel obligations-panel">
              <div className="panel-heading">
                <div>
                  <div className="section-kicker">NEXT OBLIGATIONS</div>
                  <h2>Filing readiness</h2>
                </div>
                <Link className="text-arrow" href="/filings/">
                  Calendar <ArrowUpRight size={14} />
                </Link>
              </div>
              {isSample ? (
                <div className="obligation-list">
                  {sampleObligations.map((item) => (
                    <div className="obligation-item" key={item.title}>
                      <div>
                        <b>{item.title}</b>
                        <small>{item.detail}</small>
                      </div>
                      <span
                        className={`state-badge ${
                          item.good ? "state-available" : "state-pending"
                        }`}
                      >
                        <i />
                        {item.badge}
                      </span>
                    </div>
                  ))}
                </div>
              ) : (
                <div className="empty-calendar">
                  <div className="calendar-art">
                    <div className="cal-header">
                      <span />
                      <span />
                      <span />
                    </div>
                    <div className="cal-grid">
                      {Array.from({ length: 21 }, (_, i) => (
                        <i key={i} className={i === 12 ? "cal-mark" : ""} />
                      ))}
                    </div>
                  </div>
                  <b>Obligations need an issuer profile</b>
                  <p>
                    Set applicability and reporting cadence to build a dated
                    checklist. We won’t infer a filing deadline from reserve
                    data.
                  </p>
                  <Link href="/filings/">
                    Configure filing profile <ArrowUpRight size={13} />
                  </Link>
                </div>
              )}
            </section>
          </div>
          <section className="panel sources-panel">
            <div className="panel-heading source-heading">
              <div>
                <div className="section-kicker">DATA PROVENANCE</div>
                <h2>
                  Source registry <span className="count-pill">4</span>
                </h2>
              </div>
              <Link className="text-arrow" href="/evidence/">
                All sources <ArrowUpRight size={14} />
              </Link>
            </div>
            <div className="source-table">
              <div className="source-table-head">
                <span>SOURCE</span>
                <span>COLLECTION</span>
                <span>STATUS</span>
                <span>LAST VERIFIED</span>
                <span />
              </div>
              {activeSources.map((s, i) => (
                <div className="source-row" key={s.name}>
                  <div className="source-name">
                    <span className={`source-avatar ${s.color}`}>{s.icon}</span>
                    <span>
                      <b>{s.name}</b>
                      <small>{s.detail}</small>
                    </span>
                  </div>
                  <span className="source-type">
                    {i < 2
                      ? "Issuer disclosure"
                      : i === 2
                        ? "Fund look-through"
                        : "On-chain data"}
                  </span>
                  <span>
                    <span
                      className={`state-badge ${
                        s.state === "Available" ||
                        s.state === "Verified" ||
                        s.state === "Synced"
                          ? "state-available"
                          : "state-pending"
                      }`}
                    >
                      <i />
                      {s.state}
                    </span>
                  </span>
                  <span className="verified">{s.verified}</span>
                  <Link
                    className="row-arrow"
                    href="/evidence/"
                    aria-label={`Inspect ${s.name}`}
                  >
                    <ArrowUpRight size={15} />
                  </Link>
                </div>
              ))}
            </div>
          </section>
          <footer>
            <span>
              <Sparkles size={14} /> Evidence before conclusions.
            </span>
            <span>
              Sources are attributed at the point of use{" "}
              <span className="footer-dot">·</span>{" "}
              <Link href="/rules/">Rulebook v0.1.0</Link>
            </span>
          </footer>
        </div>
      </main>
    </div>
  );
}
