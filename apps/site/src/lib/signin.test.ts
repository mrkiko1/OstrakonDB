import { describe, expect, test } from "bun:test"
import { cleanEmail, isEmail, passwordProblem } from "./signin"

test("email is trimmed and lowercased", () => expect(cleanEmail("  Me@Example.COM ")).toBe("me@example.com"))

test.each(["", "me", "me@example", "me @example.com", `${"a".repeat(250)}@example.com`])("%s is not an email", (bad) => expect(isEmail(bad)).toBe(false))

describe("new password", () => {
  const good = "correct horse battery"
  test("too short", () => expect(passwordProblem("a".repeat(11), "")?.field).toBe("password"))
  test("too long", () => expect(passwordProblem("a".repeat(129), "a".repeat(129))?.field).toBe("password"))
  test("repeat differs", () => expect(passwordProblem(good, `${good}x`)?.field).toBe("again"))
  test("fine", () => expect(passwordProblem(good, good)).toBeNull())
})
