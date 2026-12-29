import {
  ChevronRight,
  FolderArchive,
  RefreshCw,
  ImageDown,
} from "lucide-react";
import { PageHeader } from "@/components/PageHeader";
import type { PageRoute } from "@/components/AppShell";
import { t, type Lang } from "@/lib/i18n";

interface HomePageProps {
  lang: Lang;
  onNavigate: (route: PageRoute) => void;
}

const PACK_FORMATS = ["CBZ", "ZIP", "PDF", "EPUB", "7Z"];
const ARCHIVE_FORMATS = ["CBZ", "ZIP", "RAR", "CBR", "PDF", "EPUB", "MOBI", "7Z"];

export function HomePage({ lang, onNavigate }: HomePageProps) {
  const cards: Array<{
    id: PageRoute;
    icon: React.ReactNode;
    title: string;
    desc: string;
    chipLabel: string;
    chips: string[];
  }> = [
    {
      id: "pack",
      icon: <FolderArchive className="h-5 w-5 text-[var(--accent)]" />,
      title: t(lang, "navPack"),
      desc: t(lang, "homePackDesc"),
      chipLabel: t(lang, "homeOutputFormats"),
      chips: PACK_FORMATS,
    },
    {
      id: "convert",
      icon: <RefreshCw className="h-5 w-5 text-[var(--accent)]" />,
      title: t(lang, "navConvert"),
      desc: t(lang, "homeConvertDesc"),
      chipLabel: t(lang, "homeInputFormats"),
      chips: ARCHIVE_FORMATS,
    },
    {
      id: "extract",
      icon: <ImageDown className="h-5 w-5 text-[var(--accent)]" />,
      title: t(lang, "navExtract"),
      desc: t(lang, "homeExtractDesc"),
      chipLabel: t(lang, "homeInputFormats"),
      chips: ARCHIVE_FORMATS,
    },
  ];

  return (
    <div className="flex flex-col">
      <PageHeader title={t(lang, "homeTitle")} subtitle={t(lang, "homeSubtitle")} />

      <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
        {cards.map((card) => (
          <button
            key={card.id}
            type="button"
            onClick={() => onNavigate(card.id)}
            className="card-interactive group relative flex cursor-pointer flex-col gap-4 p-5 text-left"
          >
            <div className="flex items-start justify-between">
              <div className="flex h-10 w-10 items-center justify-center rounded-[8px] bg-[var(--accent-soft)]">
                {card.icon}
              </div>
              <ChevronRight className="h-4 w-4 text-[var(--text-tertiary)] transition-transform duration-120 group-hover:translate-x-0.5 group-hover:text-[var(--text-secondary)]" />
            </div>

            <div className="flex-1 space-y-1.5">
              <h2 className="text-base font-semibold text-[var(--text-primary)]">
                {card.title}
              </h2>
              <p className="text-[13px] leading-5 text-[var(--text-secondary)]">
                {card.desc}
              </p>
            </div>

            <div className="flex flex-wrap items-center gap-1 pt-1">
              <span className="mr-1 text-[11px] text-[var(--text-tertiary)]">
                {card.chipLabel}
              </span>
              {card.chips.map((fmt) => (
                <span
                  key={fmt}
                  className="inline-flex h-5 items-center rounded-[4px] bg-[var(--subtle-selected)] px-1.5 text-[11px] text-[var(--text-secondary)]"
                >
                  {fmt}
                </span>
              ))}
            </div>
          </button>
        ))}
      </div>
    </div>
  );
}
