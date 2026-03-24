import { useState, useEffect } from 'react'
import { listen } from '@tauri-apps/api/event'
import type { EngineSnapshot } from './types'

export function useEngineState(): EngineSnapshot | null {
  const [state, setState] = useState<EngineSnapshot | null>(null)

  useEffect(() => {
    const unlisten = listen<EngineSnapshot>('engine-state', (event) => {
      setState(event.payload)
    })
    return () => {
      unlisten.then((fn) => fn())
    }
  }, [])

  return state
}
