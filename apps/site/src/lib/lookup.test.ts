import { describe, expect, test } from "bun:test"
import { find, normalize } from "./lookup"

describe("normalize", () => {
  test.each([
    ["  HTTPS://Free-Gift.Example/ ", "free-gift.example"],
    ["http://user:pass@free-gift.example/Claim?token=abc#x", "free-gift.example/Claim"],
    ["free-gift.example///", "free-gift.example"],
    ["", ""],
  ])("%s", (input, want) => expect(normalize(input)).toBe(want))
})

test("a host that only looks listed is not found", () => {
  const entries = [{ value: "free-gift.example", tier: "confirmed", category: "", firstSeen: "", lastSeen: "", expires: "" } as const]
  expect(find([...entries], "https://free-gift.example")).toBeDefined()
  expect(find([...entries], "free-gift.example.evil.example")).toBeUndefined()
  expect(find([...entries], "free-gift.example@evil.example")).toBeUndefined()
})
