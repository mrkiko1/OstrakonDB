import { Button, FieldError, Input, Label, TextField } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { Link, useNavigate } from "@tanstack/react-router"
import { type FormEvent, useState } from "react"
import { AuthFrame } from "../AuthFrame"
import { cleanEmail, isEmail, MIN_PASSWORD, passwordProblem } from "../lib/signin"
import { Password } from "./SignIn"

/** Without a secret in the fragment it asks for the address; with one, from the mail, for the new password. */
export function Reset() {
  const token = location.hash.slice(1)
  return token ? <NewPassword token={token} /> : <Ask />
}

function Ask() {
  const [email, setEmail] = useState("")
  const [error, setError] = useState("")
  const [sent, setSent] = useState(false)
  const [busy, setBusy] = useState(false)
  const submit = async (e: FormEvent) => {
    e.preventDefault()
    const clean = cleanEmail(email)
    if (!isEmail(clean)) return setError("Enter a full email address, like name@example.com.")
    setBusy(true)
    try {
      await must(site.POST("/site/password/forgot", { body: { email: clean } }))
      setSent(true)
    } catch (failure) {
      setError(messageOf(failure))
    } finally {
      setBusy(false)
    }
  }
  if (sent) {
    return (
      <AuthFrame title="Check your mail">
        <p className="text-center">If that address has an account, a link to choose a new password is on its way. It works for one hour.</p>
      </AuthFrame>
    )
  }
  return (
    <AuthFrame title="Reset your password">
      <form noValidate onSubmit={submit} className="flex flex-col gap-2">
        <TextField value={email} onChange={setEmail} isInvalid={error !== ""} type="email" maxLength={254} autoFocus>
          <Label>Email</Label>
          <Input autoComplete="username" />
          <div className="min-h-5 text-sm">{error && <FieldError>{error}</FieldError>}</div>
        </TextField>
        <Button type="submit" fullWidth isPending={busy}>
          Send the link
        </Button>
      </form>
    </AuthFrame>
  )
}

function NewPassword({ token }: { token: string }) {
  const navigate = useNavigate()
  const [password, setPassword] = useState("")
  const [again, setAgain] = useState("")
  const [error, setError] = useState({ password: "", again: "" })
  const [busy, setBusy] = useState(false)
  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setError({ password: "", again: "" })
    const problem = passwordProblem(password, again)
    if (problem) return setError((x) => ({ ...x, [problem.field]: problem.message }))
    setBusy(true)
    try {
      await must(site.POST("/site/password/reset", { body: { token, password } }))
      navigate({ to: "/signin" })
    } catch (failure) {
      setError((x) => ({ ...x, password: messageOf(failure) }))
    } finally {
      setBusy(false)
    }
  }
  return (
    <AuthFrame title="Choose a new password">
      <form noValidate onSubmit={submit} className="flex flex-col gap-2">
        <Password
          label="New password"
          value={password}
          onChange={setPassword}
          error={error.password}
          hint={`At least ${MIN_PASSWORD} characters.`}
          autoComplete="new-password"
          autoFocus
        />
        <Password label="Type it again" value={again} onChange={setAgain} error={error.again} autoComplete="new-password" />
        <Button type="submit" fullWidth isPending={busy}>
          Save and sign in again
        </Button>
        <p className="mt-2 text-center text-sm text-muted">This signs you out everywhere else.</p>
      </form>
      <p className="mt-4 text-center text-sm">
        <Link to="/signin" className="text-link underline">
          Back to sign in
        </Link>
      </p>
    </AuthFrame>
  )
}
