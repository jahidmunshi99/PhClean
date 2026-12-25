import { useEffect, useRef, useState } from 'react'

/** Reads a text to screen readers when it changes and then rests for `pause` milliseconds. */
export function Say({ text, pause = 500 }: { text: string; pause?: number }) {
  const [said, setSaid] = useState('')
  const first = useRef(text)
  useEffect(() => {
    if (text === first.current) return
    const timer = setTimeout(() => {
      first.current = ''
      setSaid(text)
    }, pause)
    return () => clearTimeout(timer)
  }, [text, pause])
  return <p className="vh" role="status">{said}</p>
}

/** For progress: says the newest text now and then at most every `every` milliseconds. */
export function SaySometimes({ text, every = 10_000 }: { text: string; every?: number }) {
  const [said, setSaid] = useState(text)
  const newest = useRef(text)
  useEffect(() => {
    newest.current = text
  }, [text])
  useEffect(() => {
    const timer = setInterval(() => setSaid(newest.current), every)
    return () => clearInterval(timer)
  }, [every])
  return <p className="vh" role="status">{said}</p>
}
