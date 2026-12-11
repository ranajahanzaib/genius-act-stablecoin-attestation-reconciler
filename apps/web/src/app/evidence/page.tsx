import { DetailPage } from "@/components/detail-page";
import { FileCheck2 } from "lucide-react";
export default function Page() {
  return (
    <DetailPage
      eyebrow="PROVENANCE & DOCUMENTS"
      title="Evidence library"
      description="Each source artifact should retain its original URL, SHA-256, reporting date, retrieval time, parser version, and extraction review state."
      icon={<FileCheck2 size={17} />}
      items={[
        {
          title: "Circle transparency",
          body: "Official page lists monthly third-party USDC assurance and historical reserve reports. The live page is reachable; document files and field-level extracts are not yet ingested.",
          link: "https://www.circle.com/transparency",
          linkLabel: "Open source page",
        },
        {
          title: "Tether transparency",
          body: "Official transparency source publishes circulation information and quarterly reserve reports. Reserve reports must remain at their reported cadence.",
          link: "https://tether.to/en/transparency/",
          linkLabel: "Open source page",
        },
        {
          title: "SEC Form N-MFP datasets",
          body: "Target Circle Reserve Fund series S000077205 and registrant CIK 0000844779; verify fund identifiers from filing data before holdings are relied upon.",
          link: "https://www.sec.gov/data-research/sec-markets-data/dera-form-n-mfp-data-sets",
          linkLabel: "SEC dataset information",
        },
        {
          title: "Ethereum archive node",
          body: "Configure an archive-capable Ethereum JSON-RPC URL to resolve historical blocks and call totalSupply() at report timestamps. No current supply substitutes for failed historical lookups.",
        },
      ]}
    />
  );
}
