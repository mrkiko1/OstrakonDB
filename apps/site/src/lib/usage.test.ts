import { expect, test } from "bun:test"
import { monthSoFar } from "./usage"

test("only the current calendar month counts", () => {
  expect(monthSoFar([5, 7, 11], new Date(Date.UTC(2026, 10, 30)))).toBe(18)
})

test("no days, nothing used", () => expect(monthSoFar([], new Date(Date.UTC(2026, 0, 1)))).toBe(0))
