import { expect, test } from "bun:test"
import { dayName, niceTop, total } from "./chart"

test("total", () => {
  expect(total([])).toBe(0)
  expect(total([1, 2, 3])).toBe(6)
})

test.each([
  [0, 2],
  [2, 2],
  [3, 4],
  [45, 100],
  [2420, 4000],
])("the top over %d is %d", (peak, top) => expect(niceTop(peak)).toBe(top))

test("day names cross a month and a year", () => {
  const first = new Date(Date.UTC(2026, 11, 30))
  expect(dayName(first, 0)).toBe("30 Dec")
  expect(dayName(first, 2)).toBe("1 Jan")
})
