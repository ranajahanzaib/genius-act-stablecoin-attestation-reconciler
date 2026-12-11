import { DetailPage } from "@/components/detail-page";
import { Clock3 } from "lucide-react";
export default function Page() {
  return (
    <DetailPage
      eyebrow="OBLIGATION MANAGEMENT"
      title="Filing calendar"
      description="A dated checklist depends on issuer status, regulator, jurisdiction, approved waivers, and rule version. No deadlines are inferred from reserve coverage."
      icon={<Clock3 size={17} />}
      items={[
        {
          title: "Issuer profile required",
          body: "Select the issuer and applicable regulatory pathway before generating obligations. A reserve attestation does not establish legal authorization.",
        },
        {
          title: "Evidence-linked checklist",
          body: "Each obligation should include its legal citation, due-date basis, evidence required, owner, review status, and version history.",
        },
        {
          title: "Cadence stays source-specific",
          body: "Circle describes monthly third-party assurance. Tether describes quarterly reserve reports. Neither cadence should be extrapolated into invented filings.",
        },
      ]}
    />
  );
}
