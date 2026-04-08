import { Button } from '../ui/button'

interface CommandConfirmDialogProps {
  command: string
  onConfirm: () => void
  onCancel: () => void
}

export function CommandConfirmDialog({ command, onConfirm, onCancel }: CommandConfirmDialogProps) {
  return (
    <div className="p-4">
      <p className="mb-2">The assistant wants to run:</p>
      <pre className="rounded bg-muted p-2 text-sm">{command}</pre>
      <div className="mt-4 flex gap-2">
        <Button onClick={onConfirm}>Allow</Button>
        <Button onClick={onCancel}>Deny</Button>
      </div>
    </div>
  )
}
