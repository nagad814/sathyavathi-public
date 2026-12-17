let markMounted = () => {}
const mounted = new Promise<void>((resolve) => {
  markMounted = resolve
})

/** Holds a toast sent before the Toaster listens; the lazy Toaster calls this once it does. */
export const toasterMounted = () => markMounted()

export type ToastData = {
  id?: string
  description?: string
  duration?: number
  action?: { label: string; onClick: () => void }
}

// The toast runtime loads with the first toast, outside the first-visit bundle (D39);
// the lazy Toaster shares its chunk.
const sdkToast = async () => {
  const [module] = await Promise.all([import('@ui-sdk/react/toast'), mounted])
  return module.toast
}

const show =
  (kind: 'success' | 'error') => (message: string, data?: ToastData) =>
    void sdkToast().then((toast) =>
      toast[kind](message, {
        id: data?.id,
        description: data?.description,
        duration: data?.duration,
        action: data?.action
          ? { label: data.action.label, onAction: data.action.onClick }
          : undefined,
      })
    )

export const toast = {
  success: show('success'),
  error: show('error'),
}
