"use client";

import { Calculator } from "lucide-react";
import { useState } from "react";

const SCALE = 10_000n;

function parseFixedDecimal(input: string): bigint | null {
  const trimmed = input.trim();
  if (!trimmed) return null;
  const neg = trimmed.startsWith("-");
  const body = neg ? trimmed.slice(1) : trimmed;
  if (!/^\d+(\.\d{1,4})?$/.test(body)) return null;
  const [whole, frac = ""] = body.split(".");
  const padded = frac.padEnd(4, "0");
  const mag = BigInt(whole) * SCALE + BigInt(padded);
  return neg ? -mag : mag;
}

function formatFixedDecimal(minor: bigint): string {
  const sign = minor < 0n ? "-" : "";
  const abs = minor < 0n ? -minor : minor;
  const whole = abs / SCALE;
  const frac = (abs % SCALE).toString().padStart(4, "0");
  return `${sign}${whole.toLocaleString("en-US")}.${frac}`;
}

export function ReconciliationWorkbench() {
  const [reserves, setReserves] = useState("45200000000.0000");
  const [liabilities, setLiabilities] = useState("45198500000.5000");
  const [reserveScope, setReserveScope] = useState("issuer-usdc");
  const [liabilityScope, setLiabilityScope] = useState("issuer-usdc");
  const [reserveAsOf, setReserveAsOf] = useState("2026-01-31");
  const [liabilityAsOf, setLiabilityAsOf] = useState("2026-01-31");

  const evaluate = () => {
    if (
      !reserveScope.trim() ||
      !liabilityScope.trim() ||
      !reserveAsOf.trim() ||
      !liabilityAsOf.trim()
    ) {
      return {
        status: "NOT_EVALUATED" as const,
        reason: "Scope and as-of dates are required.",
      };
    }
    if (reserveScope !== liabilityScope || reserveAsOf !== liabilityAsOf) {
      return {
        status: "NOT_COMPARABLE" as const,
        reason: "Amounts must have matching scope and as-of dates.",
      };
    }
    if (!reserves.trim() || !liabilities.trim()) {
      return {
        status: "NOT_EVALUATED" as const,
        reason: "Both reserve and liability amounts are required.",
      };
    }
    const r = parseFixedDecimal(reserves);
    const l = parseFixedDecimal(liabilities);
    if (r === null || l === null) {
      return {
        status: "INVALID_INPUT" as const,
        reason: "Amounts must be decimals with at most 4 fractional digits.",
      };
    }
    const delta = r - l;
    return {
      status: "EVALUATED" as const,
      reserves: formatFixedDecimal(r),
      liabilities: formatFixedDecimal(l),
      surplus: formatFixedDecimal(delta > 0n ? delta : 0n),
      shortfall: formatFixedDecimal(delta < 0n ? -delta : 0n),
    };
  };

  const result = evaluate();

  return (
    <section className="panel detail-card">
      <div style={{ display: "flex", alignItems: "center", gap: 9 }}>
        <span className="metric-icon">
          <Calculator size={16} />
        </span>
        <h2>Exact-decimal coverage workbench</h2>
      </div>
      <div className="workbench-presets">
        <button
          type="button"
          className="preset-btn"
          onClick={() => {
            setReserves("45200000000.0000");
            setLiabilities("45198500000.5000");
            setReserveScope("issuer-usdc");
            setLiabilityScope("issuer-usdc");
            setReserveAsOf("2026-01-31");
            setLiabilityAsOf("2026-01-31");
          }}
        >
          USDC Surplus (Jan 2026)
        </button>
        <button
          type="button"
          className="preset-btn"
          onClick={() => {
            setReserves("99.0000");
            setLiabilities("100.0000");
            setReserveScope("issuer-usdc");
            setLiabilityScope("issuer-usdc");
            setReserveAsOf("2026-01-31");
            setLiabilityAsOf("2026-01-31");
          }}
        >
          Shortfall Scenario
        </button>
        <button
          type="button"
          className="preset-btn"
          onClick={() => {
            setReserves("45200000000.0000");
            setLiabilities("45198500000.5000");
            setReserveScope("issuer-usdc");
            setLiabilityScope("ethereum-usdc");
            setReserveAsOf("2026-01-31");
            setLiabilityAsOf("2026-01-31");
          }}
        >
          Scope Mismatch
        </button>
        <button
          type="button"
          className="preset-btn"
          onClick={() => {
            setReserves("100.0000");
            setLiabilities("");
            setReserveScope("issuer-usdc");
            setLiabilityScope("issuer-usdc");
            setReserveAsOf("2026-01-31");
            setLiabilityAsOf("2026-01-31");
          }}
        >
          Missing Liability
        </button>
      </div>
      <div className="workbench-grid">
        <div className="workbench-field">
          <label htmlFor="wb-reserves">Reserve amount (USD)</label>
          <input
            id="wb-reserves"
            className="workbench-input"
            value={reserves}
            onChange={(e) => setReserves(e.target.value)}
          />
        </div>
        <div className="workbench-field">
          <label htmlFor="wb-reserve-scope">Reserve scope</label>
          <input
            id="wb-reserve-scope"
            className="workbench-input"
            value={reserveScope}
            onChange={(e) => setReserveScope(e.target.value)}
          />
        </div>
        <div className="workbench-field">
          <label htmlFor="wb-reserve-date">Reserve as-of</label>
          <input
            id="wb-reserve-date"
            className="workbench-input"
            value={reserveAsOf}
            onChange={(e) => setReserveAsOf(e.target.value)}
          />
        </div>
        <div className="workbench-field">
          <label htmlFor="wb-liabilities">Liability amount (USD)</label>
          <input
            id="wb-liabilities"
            className="workbench-input"
            value={liabilities}
            onChange={(e) => setLiabilities(e.target.value)}
          />
        </div>
        <div className="workbench-field">
          <label htmlFor="wb-liability-scope">Liability scope</label>
          <input
            id="wb-liability-scope"
            className="workbench-input"
            value={liabilityScope}
            onChange={(e) => setLiabilityScope(e.target.value)}
          />
        </div>
        <div className="workbench-field">
          <label htmlFor="wb-liability-date">Liability as-of</label>
          <input
            id="wb-liability-date"
            className="workbench-input"
            value={liabilityAsOf}
            onChange={(e) => setLiabilityAsOf(e.target.value)}
          />
        </div>
      </div>
      <div
        className={`workbench-result ${
          result.status === "EVALUATED" ? "is-evaluated" : "is-warning"
        }`}
      >
        <div className="workbench-stat">
          <small>Status</small>
          <b>{result.status}</b>
        </div>
        {result.status === "EVALUATED" ? (
          <>
            <div className="workbench-stat">
              <small>Reserves / Liabilities</small>
              <b>${result.reserves}</b>
            </div>
            <div className="workbench-stat">
              <small>Surplus</small>
              <b>${result.surplus}</b>
            </div>
            <div className="workbench-stat">
              <small>Shortfall</small>
              <b>${result.shortfall}</b>
            </div>
          </>
        ) : (
          <div className="workbench-stat" style={{ gridColumn: "span 3" }}>
            <small>Reason</small>
            <b>{result.reason}</b>
          </div>
        )}
      </div>
    </section>
  );
}
