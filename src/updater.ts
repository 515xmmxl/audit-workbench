import { reactive } from "vue";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { message } from "./appDialog";
import { errText } from "./utils";

export type UpdateStatus = "idle" | "checking" | "up-to-date" | "available" | "downloading" | "error";

export const updater = reactive({
  status: "idle" as UpdateStatus,
  version: "",
  notes: "",
  error: "",
  progress: 0,
  /** 是否显示更新弹窗（发现新版本或正在下载/安装失败时） */
  prompt: false,
  /** 下载/安装阶段错误，显示在更新弹窗内 */
  installError: "",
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
        await message("当前已是最新版本。", { title: "检查更新", kind: "success" });
      }
      return;
    }
    pendingUpdate = update;
    updater.version = update.version;
    updater.notes = update.body ?? "";
    updater.installError = "";
    updater.status = "available";
    // 启动时的静默检查只更新状态（顶栏胶囊提示新版本），不弹窗打断用户
    if (!silent) requestInstall();
  } catch (e) {
    updater.status = "error";
    updater.error = errText(e);
    if (!silent) {
      await message(`检查更新失败：${errText(e)}`, { title: "检查更新", kind: "warning" });
    }
  }
}

/** 用户主动更新时打开更新弹窗 */
export function requestInstall(): void {
  if (!pendingUpdate) return;
  updater.installError = "";
  updater.prompt = true;
}

/** 关闭更新弹窗（下载过程中不允许关闭） */
export function dismissPrompt(): void {
  if (updater.status === "downloading") return;
  updater.prompt = false;
  updater.installError = "";
}

/** 下载并安装已发现的更新，完成后重启应用 */
export async function installUpdate(): Promise<void> {
  const update = pendingUpdate;
  if (!update || updater.status === "downloading") return;
  updater.prompt = true;
  updater.status = "downloading";
  updater.progress = 0;
  updater.installError = "";
  try {
    let total = 0;
    let downloaded = 0;
    await update.downloadAndInstall((event) => {
      if (event.event === "Started") {
        total = event.data.contentLength ?? 0;
      } else if (event.event === "Progress") {
        downloaded += event.data.chunkLength;
        updater.progress = total ? Math.min(100, Math.round((downloaded / total) * 100)) : 0;
      } else if (event.event === "Finished") {
        updater.progress = 100;
      }
    });
    await relaunch();
  } catch (e) {
    updater.status = "error";
    updater.error = errText(e);
    updater.installError = errText(e);
  }
}
