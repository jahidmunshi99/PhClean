const whole = new Intl.NumberFormat('en-US')

export const number = (n: number) => whole.format(n)

/** Windows counts 1,024 bytes as a kilobyte, macOS and most Linux desktops count 1,000. */
let step = 1000
export function setUnits(system: string) {
  step = system === 'windows' ? 1024 : 1000
}

/** Three digits are enough to compare: 3.63 GB, 61.4 GB, 402 GB. */
export function size(bytes: number): string {
  const units = ['bytes', 'KB', 'MB', 'GB', 'TB']
  let n = bytes
  let unit = 0
  // 999.5 would be rounded to 1000.
  while (n >= (unit === 0 ? step : 999.5) && unit < units.length - 1) {
    n /= step
    unit++
  }
  if (unit === 0) return n === 1 ? '1 byte' : `${n} bytes`
  return `${n.toFixed(n < 9.995 ? 2 : n < 99.95 ? 1 : 0)} ${units[unit]}`
}

const sameDay = (a: Date, b: Date) => a.toDateString() === b.toDateString()

/** Like "today at 14:21" or "18 December at 09:12". `seconds` counts since 1970. */
export function when(seconds: number, now = new Date()): string {
  const d = new Date(seconds * 1000)
  const time = d.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })
  if (sameDay(d, now)) return `today at ${time}`
  const year = d.getFullYear() === now.getFullYear() ? undefined : 'numeric'
  return `${d.toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year })} at ${time}`
}

export const clock = (d: Date) => d.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })

export const day = (seconds: number) =>
  new Date(seconds * 1000).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' })

export const capital = (s: string) => s.charAt(0).toUpperCase() + s.slice(1)

export function duration(seconds: number): string {
  if (seconds < 60) return seconds === 1 ? '1 second' : `${seconds} seconds`
  const minutes = Math.round(seconds / 60)
  return minutes === 1 ? '1 minute' : `${number(minutes)} minutes`
}

/**
 * File names are shown as they are, but characters that nobody can see, or that turn the direction of the text, are made
 * visible. A name can then not pretend to be another one.
 */
export const honest = (name: string) =>
  name.replace(/[\u0000-\u001f\u007f-\u009f\u00ad\u200b-\u200f\u2028-\u202e\u2060-\u206f\ufeff\ufffc]/g, (c) => `[U+${c.charCodeAt(0).toString(16).toUpperCase().padStart(4, '0')}]`)
