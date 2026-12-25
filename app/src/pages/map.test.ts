import { expect, test } from 'vitest'
import { inside, next } from './Storage'

const box = (x: number, y: number, w: number, h: number) => ({ area: null, x, y, w, h })

test('arrow keys go to the nearest area in their direction', () => {
  // A large area on the left, two on the right, one above the other.
  const boxes = [box(0, 0, 60, 100), box(60, 0, 40, 50), box(60, 50, 40, 50)]
  expect(next(boxes, 0, 'ArrowRight')).toBeGreaterThan(0)
  expect(next(boxes, 1, 'ArrowDown')).toBe(2)
  expect(next(boxes, 2, 'ArrowLeft')).toBe(0)
  expect(next(boxes, 0, 'ArrowLeft'), 'nothing is there').toBe(0)
  expect(next([], 0, 'ArrowLeft')).toBe(0)
})

test('folders lose the path of the only measured place', () => {
  expect(inside(['/home/me'], '/home/me/Videos')).toBe('Videos')
  expect(inside(['C:\\Users\\me'], 'C:\\Users\\me\\Videos')).toBe('Videos')
  expect(inside(['C:\\'], 'C:\\Windows')).toBe('Windows')
  expect(inside(['/home/me'], '/home/me')).toBe('/home/me')
  expect(inside(['/a', '/b'], '/a/x')).toBe('/a/x')
})
