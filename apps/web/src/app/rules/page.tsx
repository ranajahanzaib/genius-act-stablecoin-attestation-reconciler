import { DetailPage } from "@/components/detail-page";
import { BookOpenCheck } from "lucide-react";
export default function Page() {
  return (
    <DetailPage
      eyebrow="VERSIONED RULEBOOK"
      title="Regulatory applicability"
      description="Rules are evaluated against an issuer profile, jurisdiction, dates, and evidence. Readiness and legally effective requirements remain separate evaluations."
      icon={<BookOpenCheck size={17} />}
      note="The GENIUS Act’s effective date is statutorily tied to the earlier of 18 months after enactment or 120 days after final implementing regulations. Confirm the applicable trigger, later amendments, regulator rules, and issuer pathway before evaluating a period."
      items={[
        {
          title: "12 U.S.C. Chapter 56",
          body: "Federal statutory text for regulation of payment stablecoins. Rule definitions and applicability require section-level mapping and effective-date treatment.",
          link: "https://uscode.house.gov/us/usc/t12/chapter56.html",
          linkLabel: "Read official US Code",
        },
        {
          title: "Historical readiness",
          body: "Track evidence readiness before effective requirements apply. Do not characterize historical conduct as a violation of a future-effective requirement.",
        },
        {
          title: "Rulebook versioning",
          body: "Persist the version used for each evaluation. A prospective rulebook run must not overwrite a historical evaluation.",
        },
      ]}
    />
  );
}
