import { expect, test } from "bun:test"
import { APPLE_CURVE_EXTENT, continuousExtents, continuousRadii, unclaimed } from "./appleCorners"

const radii = (value: string) => [value, value, value, value]

test.each(["6px", "8px", "10px", "12px", "32px"])("draws %s as a continuous corner", (value) => {
  const radius = Number.parseFloat(value)
  expect(continuousRadii(radii(value), 200, 100)).toEqual([radius, radius, radius, radius])
})

test("keeps partial corners and square sides", () => {
  expect(continuousRadii(["32px", "32px", "0px", "0px"], 390, 700)).toEqual([32, 32, 0, 0])
  expect(continuousRadii(["8px", "0px", "0px", "8px"], 72, 36)).toEqual([8, 0, 0, 8])
})

test("leaves circles, pills, tiny marks and Discord previews circular", () => {
  expect(continuousRadii(radii("12px"), 24, 24)).toBeNull()
  expect(continuousRadii(radii("9999px"), 180, 36)).toBeNull()
  expect(continuousRadii(radii("4px"), 80, 24)).toBeNull()
  expect(continuousRadii(["0.2em", "0.2em", "0.2em", "0.2em"], 80, 24)).toBeNull()
})

test("uses the token as Apple's radius and clamps to the box", () => {
  expect(continuousExtents([12, 10, 8, 6], 400, 200)).toEqual([12, 10, 8, 6].map((radius) => radius * APPLE_CURVE_EXTENT))
  expect(continuousExtents([6, 6, 6, 6], 60, 15)).toEqual([7.5, 7.5, 7.5, 7.5])
  expect(continuousExtents([32, 32, 0, 0], 390, 700)).toEqual([32 * APPLE_CURVE_EXTENT, 32 * APPLE_CURVE_EXTENT, 0, 0])
})

test("waits for React to claim an element before changing it", () => {
  expect(unclaimed({})).toBe(true)
  expect(unclaimed({ __reactFiber$x1: {} })).toBe(false)
})
