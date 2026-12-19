import { describe, expect, test } from "bun:test"
import { categories, categoryFor } from "./decide"

test("images never offer adult bait", () => {
  expect(categories(true)).not.toContain("Adult bait")
  expect(categoryFor("0", true)).toBeUndefined()
})

describe("number keys", () => {
  test("first, last and tenth", () => {
    expect(categoryFor("1", true)).toBe("Casino")
    expect(categoryFor("9", true)).toBe("Spam")
    expect(categoryFor("0", false)).toBe("Adult bait")
  })
  test.each(["", "a", "10", "Enter", "-1"])("%s picks nothing", (key) => expect(categoryFor(key, false)).toBeUndefined())
})
