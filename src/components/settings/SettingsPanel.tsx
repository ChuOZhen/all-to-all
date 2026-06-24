/**
 * SettingsPanel — Application settings view.
 * CLAUDE.md §9 — outputDir, maxConcurrent, maxFileSizeMb, theme, historyLimit, defaultQuality.
 * Phase 1: Basic controls; persistence via Tauri store plugin in Phase 2+.
 */

import { useSettingsStore } from "../../stores/settingsStore";
import { Select } from "../ui/Select";
import type { ThemeMode } from "../../types";

export function SettingsPanel() {
  const { settings, updateSettings, resetSettings } = useSettingsStore();

  return (
    <div className="bg-surface-container-lowest rounded-xl border border-outline-variant overflow-hidden shadow-sm">
      <div className="px-md py-sm bg-surface-container-low border-b border-outline-variant">
        <span className="font-label-caps text-label-caps text-on-surface-variant uppercase tracking-wider">
          Settings
        </span>
      </div>
      <div className="p-xl space-y-xl">
        {/* Output Directory */}
        <div className="flex items-center justify-between">
          <div>
            <label className="font-body-md text-body-md text-on-surface font-bold">
              Output Directory
            </label>
            <p className="font-body-sm text-body-sm text-on-surface-variant">
              Where converted files are saved. Leave empty to use the source file's directory.
            </p>
          </div>
          <input
            type="text"
            className="bg-surface-container-low border border-outline-variant rounded-lg px-md py-sm font-code-md text-code-md text-on-surface w-[300px] focus:outline-none focus:border-primary"
            placeholder="e.g. C:\Users\Documents\Output"
            value={settings.outputDir ?? ""}
            onChange={(e) => updateSettings({ outputDir: e.target.value || null })}
          />
        </div>

        {/* Theme */}
        <div className="flex items-center justify-between">
          <div>
            <label className="font-body-md text-body-md text-on-surface font-bold">
              Theme
            </label>
            <p className="font-body-sm text-body-sm text-on-surface-variant">
              Choose light, dark, or follow system preference.
            </p>
          </div>
          <Select
            variant="lg"
            value={settings.theme}
            onChange={(e) => updateSettings({ theme: e.target.value as ThemeMode })}
          >
            <option value="system">System</option>
            <option value="light">Light</option>
            <option value="dark">Dark</option>
          </Select>
        </div>

        {/* Max Concurrent */}
        <div className="flex items-center justify-between">
          <div>
            <label className="font-body-md text-body-md text-on-surface font-bold">
              Max Concurrent Conversions
            </label>
            <p className="font-body-sm text-body-sm text-on-surface-variant">
              Number of files to convert in parallel.
            </p>
          </div>
          <Select
            variant="lg"
            value={String(settings.maxConcurrent)}
            onChange={(e) =>
              updateSettings({ maxConcurrent: parseInt(e.target.value, 10) })
            }
          >
            <option value="1">1</option>
            <option value="2">2</option>
            <option value="3">3</option>
            <option value="5">5</option>
          </Select>
        </div>

        {/* Max File Size */}
        <div className="flex items-center justify-between">
          <div>
            <label className="font-body-md text-body-md text-on-surface font-bold">
              Max File Size (MB)
            </label>
            <p className="font-body-sm text-body-sm text-on-surface-variant">
              Files larger than this will be rejected.
            </p>
          </div>
          <Select
            variant="lg"
            value={String(settings.maxFileSizeMb)}
            onChange={(e) =>
              updateSettings({ maxFileSizeMb: parseInt(e.target.value, 10) })
            }
          >
            <option value="100">100</option>
            <option value="500">500</option>
            <option value="1000">1000</option>
            <option value="2000">2000</option>
          </Select>
        </div>

        {/* Default Quality */}
        <div className="flex items-center justify-between">
          <div>
            <label className="font-body-md text-body-md text-on-surface font-bold">
              Default Quality
            </label>
            <p className="font-body-sm text-body-sm text-on-surface-variant">
              Quality for lossy formats (1–100).
            </p>
          </div>
          <Select
            variant="lg"
            value={String(settings.defaultQuality)}
            onChange={(e) =>
              updateSettings({ defaultQuality: parseInt(e.target.value, 10) })
            }
          >
            <option value="60">60</option>
            <option value="75">75</option>
            <option value="85">85</option>
            <option value="95">95</option>
          </Select>
        </div>

        {/* History Limit */}
        <div className="flex items-center justify-between">
          <div>
            <label className="font-body-md text-body-md text-on-surface font-bold">
              History Limit
            </label>
            <p className="font-body-sm text-body-sm text-on-surface-variant">
              Maximum number of history entries to keep.
            </p>
          </div>
          <Select
            variant="lg"
            value={String(settings.historyLimit)}
            onChange={(e) =>
              updateSettings({ historyLimit: parseInt(e.target.value, 10) })
            }
          >
            <option value="50">50</option>
            <option value="100">100</option>
            <option value="200">200</option>
            <option value="500">500</option>
          </Select>
        </div>

        {/* Reset */}
        <div className="pt-md border-t border-outline-variant">
          <button
            className="bg-error text-on-error px-md py-sm rounded-lg font-bold hover:brightness-110 active:scale-95 transition-all"
            onClick={resetSettings}
          >
            Reset to Defaults
          </button>
        </div>
      </div>
    </div>
  );
}
