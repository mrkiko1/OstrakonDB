import { expect, test } from "bun:test"
import { categories, categoryFor, categoryName } from "./decide"

test("number keys pick categories in order, 0 is the tenth", () => {
  expect(categoryFor("1", false)).toBe("casino")
  expect(categoryFor("0", false)).toBe("adult-bait")
  expect(categoryFor("x", false)).toBeUndefined()
})

test("images never get adult bait", () => {
  expect(categories(true).some(([value]) => value === "adult-bait")).toBe(false)
  expect(categoryFor("0", true)).toBeUndefined()
})

test("labels read as words", () => expect(categoryName("qr-login")).toBe("QR login"))
