// Next.js 适配层 - 让 Onyx 组件能在 Vite 中运行

import { useRouter, useSearchParams } from './routing-adapter'

// 模拟 Next.js redirect
export function redirect(url: string) {
  window.location.href = url
}

// 模拟 Next.js metadata
export const metadata = {
  title: 'Onyx',
  description: 'Question answering for your documents',
}

// 模拟 Next.js dynamic
export const dynamic = 'force-dynamic'

// 重新导出路由适配
export { useRouter, useSearchParams }
