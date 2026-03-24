export interface ActiveCueState {
  id: string
  position: number
  state: 'playing' | 'stopped'
}

export interface EngineSnapshot {
  on_deck: string | null
  active_cues: ActiveCueState[]
  playhead: number
  locked: boolean
  panic_state: 'Normal' | 'Fading'
}
