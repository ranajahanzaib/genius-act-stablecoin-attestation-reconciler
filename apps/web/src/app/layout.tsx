import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "ReserveLedger — Evidence before conclusions",
  description:
    "Stablecoin reserve reconciliation and regulatory evidence, with source traceability.",
};

const colorSchemeInit = `try{var c=localStorage.getItem("color-scheme");if(c==="light"||c==="dark"){var m=document.querySelector('meta[name="color-scheme"]');if(m)m.content=c;}}catch(e){}`;

export default function RootLayout({
  children,
}: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en" suppressHydrationWarning>
      <head>
        <meta name="color-scheme" content="light dark" />
        <script dangerouslySetInnerHTML={{ __html: colorSchemeInit }} />
      </head>
      <body>{children}</body>
    </html>
  );
}
