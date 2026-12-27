import { reactive } from "vue";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { confirm, message } from "@tauri-apps/plugin-dialog";
import { errText } from "./utils";

export type UpdateStatus = "idle" | "checking" | "up-to-date" | "available" | "downloading" | "error";

export const updater = reactive({
  status: "idle" as UpdateStatus,
  version: "",
  notes: "",
  error: "",
  progress: 0,
});

// Update 实例的 rid 存放在类私有槽中，被 Vue 响应式 Proxy 包裹后安装时会读不到私有成员而报错，
// 因此用普通变量持有，不放入 reactive
let pendingUpdate: Update | null = null;

/** 检查更新；silent=true 用于启动时静默检查（失败不弹窗打扰） */
export async function checkForUpdate(silent = false): Promise<void> {
  if (updater.status === "checking" || updater.status === "downloading") return;
  updater.status = "checking";
  updater.error = "";
  try {
    const update = await check();
    if (!update) {
      updater.status = "up-to-date";
      if (!silent) {
        await message("当前已是最新版本。", { title: "检查更新", kind: "info" });
      }
      return;
    }
    pendingUpdate = update;
    updater.version = update.version;
    updater.notes = update.body ?? "";
    updater.status = "available";
    // 启动时的静默检查只更新状态（顶栏胶囊提示新版本），不弹窗打断用户
    if (!silent) await requestInstall();
  } catch (e) {
    updater.status = "error";
    updater.error = errText(e);
    if (!silent) {
      await message(
        `检查更新失败：${errText(e)}\n\n（若为刚开源的项目，请确认已发布 Release 且更新公钥配置正确）`,
        { title: "检查更新", kind: "warning" },
      );
    }
  }
}

/** 用户主动更新时弹窗确认，确认后下载安装 */
export async function requestInstall(): Promise<void> {
  const update = pendingUpdate;
  if (!update) return;
  const ok = await confirm(
    `发现新版本 v${update.version}${update.body ? "\n\n更新说明：\n" + update.body : ""}\n\n是否现在下载并安装？安装完成后应用会自动重启。`,
    {
      title: "发现新版本",
      kind: "info",
      okLabel: "下载并安装",
      cancelLabel: "稍后",
    },
  );
  if (ok) await installUpdate();
}

/** 下载并安装已发现的更新，完成后重启应用 */
export async function installUpdate(): Promise<void> {
  const update = pendingUpdate;
  if (!update) return;
  updater.status = "downloading";
  updater.progress = 0;
  try {
    let total = 0;
    let downloaded = 0;
    await update.downloadAndInstall((event) => {
      if (event.event === "Started") {
        total = event.data.contentLength ?? 0;
      } else if (event.event === "Progress") {
        downloaded += event.data.chunkLength;
        updater.progress = total ? Math.min(100, Math.round((downloaded / total) * 100)) : 0;
      }
    });
    await relaunch();
  } catch (e) {
    updater.status = "error";
    updater.error = errText(e);
    await message(`更新安装失败：${errText(e)}`, { title: "更新失败", kind: "error" });
  }
}
