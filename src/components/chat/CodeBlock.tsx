// Code block with syntax highlighting
interface CodeBlockProps {
  content: string
}

export function CodeBlock({ content }: CodeBlockProps) {
  return (
    <pre className="rounded bg-muted p-3 text-sm">
      <code>{content}</code>
    </pre>
  )
}
