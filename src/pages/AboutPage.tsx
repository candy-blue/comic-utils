import { useEffect, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import {
  ExternalLink,
  Github,
  MessageSquare,
  RefreshCw,
  ArrowDownToLine,
} from "lucide-react";
import { toast } from "sonner";
import { PageHeader } from "@/components/PageHeader";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import { SettingCard, SettingGroup } from "@/components/ui/setting-card";
import { api, isTauri } from "@/lib/tauri";
import { useSettingsStore } from "@/store/settingsStore";
import { t, type Lang } from "@/lib/i18n";

const GITHUB_URL = "https://github.com/candy-blue/comic-utils";

interface AboutPageProps {
  lang: Lang;
}

export function AboutPage({ lang }: AboutPageProps) {
  const { settings, update } = useSettingsStore();
  const [checking, setChecking] = useState(false);
  const [version, setVersion] = useState("2.0.1");

  useEffect(() => {
    if (!isTauri()) return;
    getVersion()
      .then((v) => {
        if (v) setVersion(v);
      })
      .catch(() => {});
  }, []);

  const displayVersion = `v${version}`;

  const openExternal = async (url: string) => {
    if (isTauri()) {
      await openUrl(url).catch(() => window.open(url, "_blank"));
    } else {
      window.open(url, "_blank");
    }
  };

  const handleCheckUpdate = async () => {
    if (!isTauri()) return;
    setChecking(true);
    try {
      const info = await api.checkForUpdates();
      if (info.hasUpdate) {
        toast.info(t(lang, "aboutNewVersion", { latest: info.latestVersion }), {
          action: {
            label: t(lang, "aboutOpen"),
            onClick: () => openExternal(info.releaseUrl),
          },
        });
      } else {
        toast.success(t(lang, "aboutUpToDate", { v: info.currentVersion }));
      }
    } catch (err) {
      toast.warning(t(lang, "aboutUpdateFailed", { err: String(err) }));
    } finally {
      setChecking(false);
    }
  };

  return (
    <div className="flex flex-col gap-6">
      <PageHeader title={t(lang, "aboutTitle")} subtitle={t(lang, "aboutSubtitle")} />

      <div className="card flex items-center gap-5 p-6">
        <img
          src="/icon.png"
          alt="Comic Utils"
          className="h-14 w-14 rounded-xl"
          draggable={false}
        />
        <div className="space-y-1">
          <div className="flex items-center gap-2.5">
            <h2 className="text-lg font-semibold text-[var(--text-primary)]">Comic Utils</h2>
            <Badge variant="accent">{displayVersion}</Badge>
          </div>
          <p className="text-xs text-[var(--text-tertiary)]">
            {t(lang, "aboutVersion", { v: displayVersion })}
          </p>
          <p className="text-sm text-[var(--text-secondary)]">{t(lang, "aboutDesc")}</p>
        </div>
      </div>

      <SettingGroup title={t(lang, "aboutGroupUpdate")}>
        <SettingCard
          icon={<ArrowDownToLine className="h-5 w-5" />}
          title={t(lang, "aboutCheckUpdate")}
          description={`Comic Utils ${displayVersion}`}
        >
          <Button variant="accent" size="sm" disabled={checking} onClick={handleCheckUpdate}>
            <RefreshCw className={`h-3.5 w-3.5 ${checking ? "animate-spin" : ""}`} />
            {checking ? t(lang, "aboutChecking") : t(lang, "aboutCheckUpdate")}
          </Button>
        </SettingCard>

        <SettingCard
          icon={<RefreshCw className="h-5 w-5" />}
          title={t(lang, "aboutAutoUpdateTitle")}
          description={t(lang, "aboutAutoUpdateDesc")}
        >
          <Switch
            checked={settings.autoCheckUpdate}
            onCheckedChange={(v) => update({ autoCheckUpdate: v })}
          />
        </SettingCard>
      </SettingGroup>

      <SettingGroup title={t(lang, "aboutGroupLinks")}>
        <SettingCard
          icon={<Github className="h-5 w-5" />}
          title={t(lang, "aboutGithubTitle")}
          description={t(lang, "aboutGithubDesc")}
        >
          <Button variant="standard" size="sm" onClick={() => openExternal(GITHUB_URL)}>
            <ExternalLink className="h-3.5 w-3.5" />
            {t(lang, "aboutOpen")}
          </Button>
        </SettingCard>

        <SettingCard
          icon={<MessageSquare className="h-5 w-5" />}
          title={t(lang, "aboutIssuesTitle")}
          description={t(lang, "aboutIssuesDesc")}
        >
          <Button
            variant="standard"
            size="sm"
            onClick={() => openExternal(`${GITHUB_URL}/issues`)}
          >
            <ExternalLink className="h-3.5 w-3.5" />
            {t(lang, "aboutOpen")}
          </Button>
        </SettingCard>
      </SettingGroup>
    </div>
  );
}
