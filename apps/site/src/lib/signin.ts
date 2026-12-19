export const MIN_PASSWORD = 12
export const MAX_PASSWORD = 128

export const cleanEmail = (input: string) => input.trim().toLowerCase()
export const isEmail = (input: string) => input.length <= 254 && /^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(input)

/** What is wrong with a new password and its repeat, and under which field to say so. */
export function passwordProblem(password: string, again: string): { field: "password" | "again"; message: string } | null {
  if (password.length < MIN_PASSWORD) return { field: "password", message: `Use at least ${MIN_PASSWORD} characters.` }
  if (password.length > MAX_PASSWORD) return { field: "password", message: `Use at most ${MAX_PASSWORD} characters.` }
  if (password !== again) return { field: "again", message: "The two passwords don't match." }
  return null
}
