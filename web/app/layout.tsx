import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "TokenLedger | FinOps for AI Startups",
  description: "Track LLM token spend per feature and per customer and connect it to gross margin, burn rate, and CAC payback.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className="dark">
      <body className="antialiased bg-[#0F1117] text-[#F3F4F6]">
        {children}
      </body>
    </html>
  );
}
