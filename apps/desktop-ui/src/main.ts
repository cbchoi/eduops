export const PRODUCT_NAME = "EduOps Desktop";
export const LIVE_EXTERNAL_ACTION = false;

export function renderM0Status(): string {
  return `${PRODUCT_NAME}: scaffold ready; live_external_action=${LIVE_EXTERNAL_ACTION}`;
}
