import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { useEngineState } from './useEngineState'

function App() {
  const [status, setStatus] = useState('')
  const engineState = useEngineState()

  async function handleGo() {
    try {
      await invoke('go')
      setStatus('GO fired')
    } catch (e) {
      setStatus(`Error: ${e}`)
    }
  }

  return (
    <div style={{ padding: '2rem', fontFamily: 'system-ui' }}>
      <h1>Quercus</h1>

      <button
        onClick={handleGo}
        style={{
          fontSize: '2rem',
          padding: '1rem 3rem',
          cursor: 'pointer',
        }}
      >
        GO
      </button>

      {status && <p>{status}</p>}

      <h2>Engine State</h2>
      {engineState ? (
        <pre style={{ background: '#f0f0f0', padding: '1rem', borderRadius: '4px' }}>
          {JSON.stringify(engineState, null, 2)}
        </pre>
      ) : (
        <p>No engine active (load a show to begin)</p>
      )}
    </div>
  )
}

export default App
