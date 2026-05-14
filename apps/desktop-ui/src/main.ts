export const PRODUCT_NAME = "EduOps Desktop";
export const UI_SHELL = "tauri2-webview2-shell";
export const ADAPTER_MODES = ["fake", "local"] as const;
export const LIVE_EXTERNAL_ACTION = false;
export const DIRECT_UI_FILESYSTEM_ACCESS = false;
export const DIRECT_UI_GIT_ACCESS = false;
export const NETWORK_REQUEST_ENABLED = false;

export interface ShellStatusModel {
  productName: string;
  uiShell: string;
  adapterModes: readonly string[];
  liveExternalAction: boolean;
  directUiFilesystemAccess: boolean;
  directUiGitAccess: boolean;
  networkRequestEnabled: boolean;
  primaryActionLabel: string;
}

export function createShellStatusModel(): ShellStatusModel {
  return {
    productName: PRODUCT_NAME,
    uiShell: UI_SHELL,
    adapterModes: ADAPTER_MODES,
    liveExternalAction: LIVE_EXTERNAL_ACTION,
    directUiFilesystemAccess: DIRECT_UI_FILESYSTEM_ACCESS,
    directUiGitAccess: DIRECT_UI_GIT_ACCESS,
    networkRequestEnabled: NETWORK_REQUEST_ENABLED,
    primaryActionLabel: "Create local course",
  };
}

export interface SliceAActionEvidenceModel {
  courseId: string;
  auditEventId: string;
  evidencePath: string;
  fakeGitStatus: string;
  fakeGitCheckpoint: string;
  githubMutationMade: boolean;
  remoteOriginUrl: string;
}

export function createSliceAActionEvidenceModel(): SliceAActionEvidenceModel {
  return {
    courseId: "course_eduops-m0_2026-spring",
    auditEventId: "audit_course_create_req-ui-slice-a-001",
    evidencePath: "build/evidence/slice-a/local-skeleton",
    fakeGitStatus: "clean",
    fakeGitCheckpoint: "local_checkpoint",
    githubMutationMade: false,
    remoteOriginUrl: "<none>",
  };
}

export function renderM0Status(): string {
  return `${PRODUCT_NAME}: scaffold ready; live_external_action=${LIVE_EXTERNAL_ACTION}`;
}

export function renderShellStatus(model: ShellStatusModel = createShellStatusModel()): string {
  return [
    model.productName,
    `ui_shell=${model.uiShell}`,
    `adapter_modes=${model.adapterModes.join(",")}`,
    `live_external_action=${model.liveExternalAction}`,
    `direct_ui_filesystem_access=${model.directUiFilesystemAccess}`,
    `direct_ui_git_access=${model.directUiGitAccess}`,
    `network_request_enabled=${model.networkRequestEnabled}`,
    model.primaryActionLabel,
  ].join("; ");
}
