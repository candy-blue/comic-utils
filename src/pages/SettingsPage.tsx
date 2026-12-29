import { Bell, Cpu, FileWarning, Languages, Layers, Palette } from "lucide-react";
import { toast } from "sonner";
import { PageHeader } from "@/components/PageHeader";
import { Switch } from "@/components/ui/switch";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { SettingCard, SettingGroup } from "@/components/ui/setting-card";
import { api, isTauri, type ConflictPolicy, type WindowMaterial } from "@/lib/tauri";
import { useSettingsStore } from "@/store/settingsStore";
import { t, type Lang } from "@/lib/i18n";

interface SettingsPageProps {
  lang: Lang;
}

export function SettingsPage({ lang }: SettingsPageProps) {
  const { settings, systemIsDark, update } = useSettingsStore();

  const systemLabel = systemIsDark
    ? t(lang, "settingsThemeSystemNowDark")
    : t(lang, "settingsThemeSystemNowLight");

  const handleMaterialChange = async (value: string) => {
    const next = value as WindowMaterial;
    if (next === settings.windowMaterial) return;
    await update({ windowMaterial: next });

    if (isTauri()) {
      toast.info(t(lang, "toastMaterialSaved"), {
        action: {
          label: t(lang, "btnRestartNow"),
          onClick: () => {
            api.restartApp().catch(() => {});
          },
        },
      });
    } else {
      toast.info(t(lang, "toastMaterialSaved"));
    }
  };

  return (
    <div className="flex flex-col gap-6">
      <PageHeader title={t(lang, "settingsTitle")} subtitle={t(lang, "settingsSubtitle")} />

      <SettingGroup title={t(lang, "settingsGroupGeneral")}>
        <SettingCard
          icon={<Languages className="h-5 w-5" />}
          title={t(lang, "settingsLangTitle")}
          description={t(lang, "settingsLangDesc")}
        >
          <Select
            value={settings.language}
            onValueChange={async (v) => {
              const nextLang = v as Lang;
              await update({ language: nextLang });
              toast.success(t(nextLang, "toastLangChanged"));
            }}
          >
            <SelectTrigger>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="zh">简体中文</SelectItem>
              <SelectItem value="en">English</SelectItem>
            </SelectContent>
          </Select>
        </SettingCard>
      </SettingGroup>

      <SettingGroup title={t(lang, "settingsGroupAppearance")}>
        <SettingCard
          icon={<Palette className="h-5 w-5" />}
          title={t(lang, "settingsThemeTitle")}
          description={t(lang, "settingsThemeDesc")}
        >
          <Select
            value={settings.theme}
            onValueChange={(v) => update({ theme: v as "system" | "light" | "dark" })}
          >
            <SelectTrigger className="min-w-[200px]">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="system">{systemLabel}</SelectItem>
              <SelectItem value="light">{t(lang, "settingsThemeLight")}</SelectItem>
              <SelectItem value="dark">{t(lang, "settingsThemeDark")}</SelectItem>
            </SelectContent>
          </Select>
        </SettingCard>

        <SettingCard
          icon={<Layers className="h-5 w-5" />}
          title={t(lang, "settingsMaterialTitle")}
          description={t(lang, "settingsMaterialDesc")}
          tooltip={t(lang, "settingsMaterialTooltip")}
        >
          <Select value={settings.windowMaterial} onValueChange={handleMaterialChange}>
            <SelectTrigger className="min-w-[200px]">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="solid">{t(lang, "settingsMaterialSolid")}</SelectItem>
              <SelectItem value="mica">{t(lang, "settingsMaterialMica")}</SelectItem>
            </SelectContent>
          </Select>
        </SettingCard>
      </SettingGroup>

      <SettingGroup title={t(lang, "settingsGroupProcessing")}>
        <SettingCard
          icon={<Cpu className="h-5 w-5" />}
          title={t(lang, "settingsConcurrentTitle")}
          description={t(lang, "settingsConcurrentDesc")}
        >
          <Select
            value={String(settings.concurrentTasks)}
            onValueChange={(v) => update({ concurrentTasks: Number(v) })}
          >
            <SelectTrigger className="min-w-[100px]">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {[1, 2, 3, 4, 6, 8].map((n) => (
                <SelectItem key={n} value={String(n)}>
                  {n}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </SettingCard>

        <SettingCard
          icon={<FileWarning className="h-5 w-5" />}
          title={t(lang, "settingsConflictTitle")}
          description={t(lang, "settingsConflictDesc")}
        >
          <Select
            value={settings.conflictPolicy}
            onValueChange={(v) => update({ conflictPolicy: v as ConflictPolicy })}
          >
            <SelectTrigger className="min-w-[200px]">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="rename">{t(lang, "settingsConflictRename")}</SelectItem>
              <SelectItem value="skip">{t(lang, "settingsConflictSkip")}</SelectItem>
              <SelectItem value="overwrite">{t(lang, "settingsConflictOverwrite")}</SelectItem>
            </SelectContent>
          </Select>
        </SettingCard>

        <SettingCard
          icon={<Bell className="h-5 w-5" />}
          title={t(lang, "settingsNotifyTitle")}
          description={t(lang, "settingsNotifyDesc")}
        >
          <Switch
            checked={settings.notifyOnComplete}
            onCheckedChange={(v) => update({ notifyOnComplete: v })}
          />
        </SettingCard>
      </SettingGroup>
    </div>
  );
}
