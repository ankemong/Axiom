// 简化的路由适配 - 替代 Next.js 的路由系统
import { useState, useEffect, useCallback, createContext, useContext } from 'react'

// 路由状态
interface RouteState {
  pathname: string
  searchParams: URLSearchParams
}

const RouteContext = createContext<RouteState>({
  pathname: '/',
  searchParams: new URLSearchParams(),
})

// 提供路由上下文
export function RouteProvider({ children }: { children: React.ReactNode }) {
  const [route, setRoute] = useState<RouteState>(() => {
    const path = window.location.pathname.replace(/^\//, '') || 'app'
    return {
      pathname: '/' + path,
      searchParams: new URLSearchParams(window.location.search),
    }
  })

  useEffect(() => {
    const handlePopState = () => {
      const path = window.location.pathname.replace(/^\//, '') || 'app'
      setRoute({
        pathname: '/' + path,
        searchParams: new URLSearchParams(window.location.search),
      })
    }

    window.addEventListener('popstate', handlePopState)
    return () => window.removeEventListener('popstate', handlePopState)
  }, [])

  const push = useCallback((url: string) => {
    window.history.pushState({}, '', url)
    const path = window.location.pathname.replace(/^\//, '') || 'app'
    setRoute({
      pathname: '/' + path,
      searchParams: new URLSearchParams(window.location.search),
    })
  }, [])

  const replace = useCallback((url: string) => {
    window.history.replaceState({}, '', url)
    const path = window.location.pathname.replace(/^\//, '') || 'app'
    setRoute({
      pathname: '/' + path,
      searchParams: new URLSearchParams(window.location.search),
    })
  }, [])

  return <RouteContext.Provider value={route}>{children}</RouteContext.Provider>
}

// useRouter hook - 替代 Next.js 的 useRouter
export function useRouter() {
  const route = useContext(RouteContext)

  return {
    push: (url: string) => {
      window.history.pushState({}, '', url)
      const path = window.location.pathname.replace(/^\//, '') || 'app'
      window.dispatchEvent(new PopStateEvent('popstate'))
    },
    replace: (url: string) => {
      window.history.replaceState({}, '', url)
      const path = window.location.pathname.replace(/^\//, '') || 'app'
      window.dispatchEvent(new PopStateEvent('popstate'))
    },
    back: () => window.history.back(),
    refresh: () => window.location.reload(),
  }
}

// useSearchParams hook - 替代 Next.js 的 useSearchParams
export function useSearchParams() {
  const route = useContext(RouteContext)
  return route.searchParams
}
