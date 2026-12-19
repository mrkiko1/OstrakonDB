import { Button, FieldError, Input, Label, TextField } from "@heroui/react"
import { messageOf, must, staff } from "@ostrakondb/client"
import { useNavigate } from "@tanstack/react-router"
import { type FormEvent, useEffect, useState } from "react"

type Step = "password" | "code" | "setup"

/** Each request makes a new secret, so one request per page load, however often it renders. */
let setupRequest: Promise<{ uri: string; secret: string }> | null = null

/** Staff sign in: password, then the code from an authenticator app. The first time, it sets the app up. */
export function SignIn() {
  const navigate = useNavigate()
  const [step, setStep] = useState<Step>("password")
  const [email, setEmail] = useState("")
  const [password, setPassword] = useState("")
  const [code, setCode] = useState("")
  const [setup, setSetup] = useState<{ uri: string; secret: string } | null>(null)
  const [error, setError] = useState("")
  const [busy, setBusy] = useState(false)

  // a session that already has its password goes straight to the code
  useEffect(() => {
    staff.GET("/staff/me").then(({ data }) => {
      if (data?.second_factor) navigate({ to: "/" })
      else if (data) setStep(data.totp_ready ? "code" : "setup")
    })
  }, [navigate])

  useEffect(() => {
    if (step !== "setup" || setup) return
    setupRequest ??= must(staff.POST("/staff/totp/setup"))
    setupRequest.then(setSetup, (e) => setError(messageOf(e)))
  }, [step, setup])

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setError("")
    setBusy(true)
    try {
      if (step === "password") {
        await must(staff.POST("/staff/login", { body: { email: email.trim().toLowerCase(), password } }))
        const me = await must(staff.GET("/staff/me"))
        setStep(me.totp_ready ? "code" : "setup")
      } else {
        await must(staff.POST("/staff/totp", { body: { code } }))
        navigate({ to: "/" })
      }
    } catch (failure) {
      setError(messageOf(failure))
    } finally {
      setBusy(false)
    }
  }

  return (
    <main className="flex min-h-dvh items-center justify-center px-4 py-6">
      <form noValidate onSubmit={submit} className="flex w-full max-w-100 flex-col gap-2">
        <p className="mb-6 text-center text-xl font-medium">OstrakonDB staff</p>
        <h1 className="mb-2 text-center text-2xl font-medium">
          {step === "password" ? "Sign in" : step === "setup" ? "Set up your authenticator app" : "Enter your code"}
        </h1>
        {step === "password" ? (
          <>
            <TextField value={email} onChange={setEmail} type="email" autoFocus>
              <Label>Email</Label>
              <Input autoComplete="username" />
            </TextField>
            <TextField value={password} onChange={setPassword} type="password">
              <Label>Password</Label>
              <Input autoComplete="current-password" />
            </TextField>
          </>
        ) : (
          <>
            {step === "setup" && (
              <div className="mb-2 flex flex-col gap-2 text-muted">
                <p>Add an account in your authenticator app with this key, then enter the code it shows.</p>
                <p className="rounded-(--dash-corner) bg-default p-3 text-foreground [overflow-wrap:anywhere]">{setup?.secret ?? ""}</p>
                {setup && (
                  <a className="text-link underline" href={setup.uri}>
                    Open in an authenticator app on this device
                  </a>
                )}
              </div>
            )}
            <TextField value={code} onChange={setCode} inputMode="numeric" maxLength={6} autoFocus>
              <Label>Six digit code</Label>
              <Input autoComplete="one-time-code" />
            </TextField>
          </>
        )}
        <div className="min-h-5 text-sm">{error && <FieldError>{error}</FieldError>}</div>
        <Button type="submit" fullWidth isPending={busy}>
          {step === "password" ? "Continue" : "Sign in"}
        </Button>
      </form>
    </main>
  )
}
