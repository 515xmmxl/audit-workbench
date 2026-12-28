import { reactive } from "vue";

export type DialogKind = "info" | "success" | "warning" | "error";

export interface DialogOptions {
  title?: string;
  kind?: DialogKind;
  okLabel?: string;
  cancelLabel?: string;
}

interface DialogState {
  open: boolean;
  mode: "message" | "confirm";
  kind: DialogKind;
  title: string;
  message: string;
  okLabel: string;
  cancelLabel: string;
  resolve: ((result: boolean) => void) | null;
}

export const appDialog = reactive<DialogState>({
  open: false,
  mode: "message",
  kind: "info",
  title: "",
  message: "",
  okLabel: "确定",
  cancelLabel: "取消",
  resolve: null,
});

function present(mode: "message" | "confirm", text: string, options: DialogOptions): Promise<boolean> {
  if (appDialog.resolve) {
    const previous = appDialog.resolve;
    appDialog.resolve = null;
    previous(false);
  }
  appDialog.mode = mode;
  appDialog.kind = options.kind ?? (mode === "confirm" ? "warning" : "info");
  appDialog.title = options.title ?? "提示";
  appDialog.message = text;
  appDialog.okLabel = options.okLabel ?? "确定";
  appDialog.cancelLabel = options.cancelLabel ?? "取消";
  appDialog.open = true;
  return new Promise<boolean>((resolve) => {
    appDialog.resolve = resolve;
  });
}

/** 应用内提示弹窗（替代系统原生消息框） */
export async function message(text: string, options: DialogOptions = {}): Promise<void> {
  await present("message", text, options);
}

/** 应用内确认弹窗（替代系统原生确认框） */
export function confirm(text: string, options: DialogOptions = {}): Promise<boolean> {
  return present("confirm", text, options);
}

export function closeDialog(result: boolean): void {
  if (!appDialog.open) return;
  const resolve = appDialog.resolve;
  appDialog.resolve = null;
  appDialog.open = false;
  resolve?.(result);
}
