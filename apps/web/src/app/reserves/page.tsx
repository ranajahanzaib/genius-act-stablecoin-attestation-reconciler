import { DetailPage } from "@/components/detail-page";
import { CircleDollarSign } from "lucide-react";
export default function Page() {
  return (
    <DetailPage
      eyebrow="RESERVE ASSETS"
      title="Reserve asset register"
      description="Reported balances, eligibility evidence, and fund look-through are tracked separately. Unknown and conditional categories remain visible until supported by evidence."
      icon={<CircleDollarSign size={17} />}
      items={[
        {
          title: "USDC · Circle Reserve Fund",
          body: "Circle identifies the Circle Reserve Fund (USDXX) as a government money market fund managed by BlackRock. Issuer level balances and underlying holdings require dated source filings before reconciliation.",
          link: "https://www.circle.com/transparency",
          linkLabel: "Circle reserve disclosures",
        },
        {
          title: "USDC · Bank deposits",
          body: "Circle describes reserve deposits held for the benefit of USDC holders. Institution level balances and measurement dates have not yet been imported.",
          link: "https://www.circle.com/transparency",
          linkLabel: "Source and cadence",
        },
        {
          title: "USDT · Reserve categories",
          body: "Tether publishes quarterly reserve reports. Do not carry a quarterly disclosure into intervening months or assume consolidated liabilities map only to USDT.",
          link: "https://tether.to/en/transparency/",
          linkLabel: "Tether transparency",
        },
      ]}
    />
  );
}
