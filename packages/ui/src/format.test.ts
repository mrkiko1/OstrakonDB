import { expect, test } from "bun:test"
import { ago, agoInSentence, category, day } from "./format"

test("dates read in UTC", () => {
  expect(day("2026-12-12")).toBe("12 December 2026")
  expect(day("2026-12-31T23:30:00Z")).toBe("31 December 2026")
})

test("recent times read relatively, old ones as dates", () => {
  const now = Date.parse("2026-12-19T12:00:00Z")
  expect(ago(null, now)).toBe("Never")
  expect(ago("2026-12-19T11:56:00Z", now)).toBe("4 minutes ago")
  expect(ago("2026-12-19T11:00:00Z", now)).toBe("1 hour ago")
  expect(ago("2026-12-18T12:00:00Z", now)).toBe("Yesterday")
  expect(ago("2026-12-01T12:00:00Z", now)).toBe("1 December 2026")
})

test("categories read as words", () => {
  expect(category("gift-phishing")).toBe("Gift phishing")
  expect(category("qr-login")).toBe("QR login")
})

test("mid-sentence, only words lose their capital", () => {
  const now = Date.parse("2026-12-19T12:00:00Z")
  expect(agoInSentence("2026-12-18T12:00:00Z", now)).toBe("yesterday")
  expect(agoInSentence("2026-12-01T12:00:00Z", now)).toBe("1 December 2026")
})
