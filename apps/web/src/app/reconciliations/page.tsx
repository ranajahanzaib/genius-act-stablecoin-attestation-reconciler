import { DetailPage } from "@/components/detail-page";
import { ReconciliationWorkbench } from "@/components/reconciliation-workbench";
import { GitCompareArrows } from "lucide-react";
export default function Page() {
  return (
    <DetailPage
      eyebrow="RECONCILIATION WORKBENCH"
      title="Reserve coverage reconciliations"
      description="Create a reproducible run from dated source evidence and chain observations. Every comparison reports scope and timing before calculating a variance."
      icon={<GitCompareArrows size={17} />}
      items={[
        {
          title: "Reported reserves ↔ reported liabilities",
          body: "Requires a same-period issuer reserve statement and matching stablecoin liabilities. Coverage and surplus are calculated with exact decimal arithmetic.",
        },
        {
          title: "Issuer circulation ↔ Ethereum total supply",
          body: "Requires an archive-capable RPC endpoint and the measurement timestamp. Different chain or global scopes are marked not comparable.",
        },
        {
          title: "Fund investment ↔ underlying holdings",
          body: "Holdings are evidence about fund assets. They are not added to the issuer’s reported investment balance, avoiding double counting.",
        },
      ]}
    >
      <ReconciliationWorkbench />
    </DetailPage>
  );
}
