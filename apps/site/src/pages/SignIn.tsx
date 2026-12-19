import { Eye, EyeSlash } from "@gravity-ui/icons"
import { Button, FieldError, Input, Label, TextField } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { Link, useNavigate } from "@tanstack/react-router"
import { type FormEvent, useState } from "react"
import { AuthFrame } from "../AuthFrame"
import { cleanEmail, isEmail, MAX_PASSWORD, MIN_PASSWORD, passwordProblem } from "../lib/signin"

type Step = "email" | "login" | "new"

export function Password({
  label,
  value,
  onChange,
  error,
  hint,
  autoComplete,
  autoFocus,
}: {
  label: string
  value: string
  onChange: (value: string) => void
  error: string
  hint?: string
  autoComplete: "current-password" | "new-password"
  autoFocus?: boolean
}) {
  const [shown, setShown] = useState(false)
  return (
    <TextField value={value} onChange={onChange} isInvalid={error !== ""} type={shown ? "text" : "password"} maxLength={MAX_PASSWORD} autoFocus={autoFocus}>
      <Label>{label}</Label>
      <div className="relative">
        <Input className="w-full pr-12" autoComplete={autoComplete} />
        <Button
          isIconOnly
          variant="ghost"
          size="sm"
          className="absolute top-1/2 right-1 -translate-y-1/2"
          aria-label={shown ? "Hide password" : "Show password"}
          onPress={() => setShown(!shown)}
        >
          {shown ? <EyeSlash /> : <Eye />}
        </Button>
      </div>
      {/* the line is held whether or not there is something to say, so nothing moves */}
      <div className="min-h-5 text-sm">{error ? <FieldError>{error}</FieldError> : <span className="text-muted">{hint}</span>}</div>
    </TextField>
  )
}

export function SignIn() {
  const navigate = useNavigate()
  const [step, setStep] = useState<Step>("email")
  const [email, setEmail] = useState("")
  const [password, setPassword] = useState("")
  const [again, setAgain] = useState("")
  const [error, setError] = useState({ email: "", password: "", again: "" })
  const [busy, setBusy] = useState(false)
  const clear = () => setError({ email: "", password: "", again: "" })

  const go = (next: Step) => {
    setPassword("")
    setAgain("")
    clear()
    setStep(next)
  }

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    clear()
    if (busy) return
    const clean = cleanEmail(email)
    if (step === "email" && !isEmail(clean)) return setError((x) => ({ ...x, email: "Enter a full email address, like name@example.com." }))
    if (step === "login" && !password) return setError((x) => ({ ...x, password: "Enter your password." }))
    if (step === "new") {
      const problem = passwordProblem(password, again)
      if (problem) return setError((x) => ({ ...x, [problem.field]: problem.message }))
    }
    setBusy(true)
    try {
      if (step === "email") {
        const { known } = await must(site.POST("/site/email", { body: { email: clean } }))
        setEmail(clean)
        return go(known ? "login" : "new")
      }
      const body = { email: clean, password }
      await must(step === "login" ? site.POST("/site/login", { body }) : site.POST("/site/register", { body }))
      navigate({ to: "/dashboard" })
    } catch (failure) {
      // the email step shows its line under the address, the others under the password
      setError((x) => ({ ...x, [step === "email" ? "email" : "password"]: messageOf(failure) }))
    } finally {
      setBusy(false)
    }
  }

  return (
    <AuthFrame title={step === "email" ? "Sign in or create an account" : step === "login" ? "Welcome back" : "Create your account"}>
      <form key={step} noValidate onSubmit={submit} className="flex flex-col gap-2">
        {step === "email" ? (
          <TextField value={email} onChange={setEmail} isInvalid={error.email !== ""} type="email" maxLength={254} autoFocus>
            <Label>Email</Label>
            <Input autoComplete="username" />
            <div className="min-h-5 text-sm">{error.email && <FieldError>{error.email}</FieldError>}</div>
          </TextField>
        ) : (
          <>
            <TextField value={email} isReadOnly type="email">
              <div className="flex items-center justify-between">
                <Label>Email</Label>
                <Button variant="ghost" size="sm" className="text-link" onPress={() => go("email")}>
                  Change
                </Button>
              </div>
              <Input autoComplete="username" />
            </TextField>
            <Password
              label="Password"
              value={password}
              onChange={setPassword}
              error={error.password}
              hint={step === "new" ? `At least ${MIN_PASSWORD} characters.` : undefined}
              autoComplete={step === "new" ? "new-password" : "current-password"}
              autoFocus
            />
            {step === "new" && <Password label="Type it again" value={again} onChange={setAgain} error={error.again} autoComplete="new-password" />}
          </>
        )}
        <Button type="submit" fullWidth isPending={busy}>
          {step === "email" ? "Continue" : step === "login" ? "Sign in" : "Create account"}
        </Button>
        {step === "new" && (
          <p className="mt-2 text-center text-sm text-muted">
            By creating an account you accept the{" "}
            <Link to="/terms" className="text-link underline">
              terms
            </Link>{" "}
            and{" "}
            <Link to="/privacy" className="text-link underline">
              privacy policy
            </Link>
            .
          </p>
        )}
      </form>
      {step === "login" && (
        <p className="mt-4 text-center text-sm">
          <Link to="/reset" className="text-link underline">
            Forgot your password?
          </Link>
        </p>
      )}
    </AuthFrame>
  )
}
