import { describe, expect, it } from "vitest";
import manifest from "../../../../data/manifests/sources.json";

describe("source registry", () => {
  it("preserves the distinct issuer report cadences", () => {
    expect(
      manifest.sources.find((source) => source.id === "circle-transparency")
        ?.cadence,
    ).toContain("monthly");
    expect(
      manifest.sources.find((source) => source.id === "tether-transparency")
        ?.cadence,
    ).toContain("quarterly");
  });

  it("does not claim issuer documents have been ingested", () => {
    expect(
      manifest.sources
        .filter((source) => source.id.endsWith("transparency"))
        .every((source) => source.retrieval === "not_ingested"),
    ).toBe(true);
  });

  it("keeps archive RPC explicitly unconfigured", () => {
    expect(
      manifest.sources.find((source) => source.id === "ethereum-mainnet")
        ?.retrieval,
    ).toBe("not_configured");
  });
});
