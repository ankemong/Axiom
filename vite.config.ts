import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import path from 'path'

// https://vitejs.dev/config/
export default defineConfig({
  plugins: [
    react({
      include: ['**/*.ts', '**/*.tsx', '**/*.js', '**/*.jsx'],
    }),
  ],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
      react: path.resolve(__dirname, './node_modules/react'),
      'react-dom': path.resolve(__dirname, './node_modules/react-dom'),
    },
  },
  optimizeDeps: {
    include: ['react', 'react-dom', 'next-themes', 'swr'],
  },
  // 处理 Next.js 特有的模块
  define: {
    'process.env.NEXT_PUBLIC_POSTHOG_KEY': 'undefined',
    'process.env.NEXT_PUBLIC_ENABLE_STATS': 'undefined',
  },
  // Vite options tailored for Tauri development
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    hmr: {
      overlay: false,
    },
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  build: {
    rollupOptions: {
      external: ['lucide-react'],
    },
  },
})
