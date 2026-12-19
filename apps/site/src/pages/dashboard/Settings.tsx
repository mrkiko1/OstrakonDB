import { Button, Modal, toast } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { day, Section, SettingRows, TitleRow } from "@ostrakondb/ui"
import { useNavigate } from "@tanstack/react-router"
import { type ReactNode, useEffect, useState } from "react"
import { useMe } from "../../lib/me"
import { passwordProblem } from "../../lib/signin"
import { Password } from "../SignIn"

const discordOutcome = {
  linked: () => toast.success("Your Discord account is linked."),
  taken: () => toast.danger("That Discord account is linked to another OstrakonDB account."),
  failed: () => toast.danger("Linking Discord did not finish. Try again."),
} as const

/** A dialog with one form, its submit button and a cancel button. */
function Dialog({
  open,
  onOpenChange,
  title,
  children,
  submit,
  busy,
  danger,
  onSubmit,
}: {
  open: boolean
  onOpenChange: (open: boolean) => void
  title: string
  children: ReactNode
  submit: string
  busy: boolean
  danger?: boolean
  onSubmit: () => void
}) {
  return (
    <Modal.Backdrop isOpen={open} onOpenChange={onOpenChange}>
      <Modal.Container>
        <Modal.Dialog className="dash-edit">
          <form
            noValidate
            className="flex flex-col"
            onSubmit={(e) => {
              e.preventDefault()
              onSubmit()
            }}
          >
            <Modal.Header>
              <Modal.Heading>{title}</Modal.Heading>
            </Modal.Header>
            <Modal.Body className="flex flex-col gap-2">{children}</Modal.Body>
            <Modal.Footer>
              <Button variant="secondary" onPress={() => onOpenChange(false)}>
                Cancel
              </Button>
              <Button type="submit" variant={danger ? "danger" : "primary"} isPending={busy}>
                {submit}
              </Button>
            </Modal.Footer>
          </form>
        </Modal.Dialog>
      </Modal.Container>
    </Modal.Backdrop>
  )
}

function ChangePassword({ onDone }: { onDone: () => void }) {
  const [open, setOpen] = useState(false)
  const [current, setCurrent] = useState("")
  const [next, setNext] = useState("")
  const [again, setAgain] = useState("")
  const [error, setError] = useState({ current: "", password: "", again: "" })
  const [busy, setBusy] = useState(false)
  const change = async () => {
    const problem = passwordProblem(next, again)
    if (problem) return setError({ current: "", password: "", again: "", [problem.field]: problem.message })
    setBusy(true)
    try {
      await must(site.POST("/site/password", { body: { current, new: next } }))
      toast.success("Password changed. Other devices are signed out.")
      setOpen(false)
      onDone()
    } catch (failure) {
      setError({ current: messageOf(failure), password: "", again: "" })
    } finally {
      setBusy(false)
    }
  }
  return (
    <>
      <Button variant="secondary" onPress={() => setOpen(true)}>
        Change
      </Button>
      <Dialog open={open} onOpenChange={setOpen} title="Change your password" submit="Change password" busy={busy} onSubmit={change}>
        <p className="text-muted">Changing it signs you out on your other devices.</p>
        <Password label="Current password" value={current} onChange={setCurrent} error={error.current} autoComplete="current-password" autoFocus />
        <Password label="New password" value={next} onChange={setNext} error={error.password} hint="At least 12 characters." autoComplete="new-password" />
        <Password label="Type it again" value={again} onChange={setAgain} error={error.again} autoComplete="new-password" />
      </Dialog>
    </>
  )
}

function DeleteAccount() {
  const navigate = useNavigate()
  const [open, setOpen] = useState(false)
  const [password, setPassword] = useState("")
  const [error, setError] = useState("")
  const [busy, setBusy] = useState(false)
  const remove = async () => {
    setBusy(true)
    try {
      await must(site.POST("/site/account/delete", { body: { password } }))
      navigate({ to: "/" })
    } catch (failure) {
      setError(messageOf(failure))
      setBusy(false)
    }
  }
  return (
    <>
      <Button variant="danger-soft" onPress={() => setOpen(true)}>
        Delete
      </Button>
      <Dialog open={open} onOpenChange={setOpen} title="Delete your account?" submit="Delete account" busy={busy} danger onSubmit={remove}>
        <p className="text-muted">Your keys stop working at once and your account is gone for good. This cannot be undone.</p>
        <Password label="Your password" value={password} onChange={setPassword} error={error} autoComplete="current-password" autoFocus />
      </Dialog>
    </>
  )
}

export function Settings() {
  const { me, reload } = useMe()
  const [sending, setSending] = useState(false)

  useEffect(() => {
    const outcome = new URLSearchParams(location.search).get("discord")
    if (outcome && outcome in discordOutcome) {
      discordOutcome[outcome as keyof typeof discordOutcome]()
      reload()
    }
  }, [reload])

  const resend = async () => {
    setSending(true)
    try {
      await must(site.POST("/site/email/resend"))
      toast.success("The link is on its way.")
    } catch (failure) {
      toast.danger(messageOf(failure))
    } finally {
      setSending(false)
    }
  }
  const unlink = async () => {
    try {
      await must(site.DELETE("/site/discord"))
      reload()
    } catch (failure) {
      toast.danger(messageOf(failure))
    }
  }

  return (
    <>
      <TitleRow title="Settings" />
      <Section title="Account">
        <SettingRows
          rows={[
            {
              title: "Email",
              value: me.confirmed ? me.email : `${me.email}, not confirmed yet`,
              action: me.confirmed ? undefined : (
                <Button variant="secondary" isPending={sending} onPress={resend}>
                  Send the link again
                </Button>
              ),
            },
            { title: "Password", value: `Changed ${day(me.password_changed_at)}`, action: <ChangePassword onDone={reload} /> },
            {
              title: "Discord",
              value: me.discord_linked ? "Linked" : "Not linked. Linking is optional.",
              action: me.discord_linked ? (
                <Button variant="secondary" onPress={unlink}>
                  Unlink
                </Button>
              ) : (
                <Button variant="secondary" onPress={() => location.assign("/site/discord/start")}>
                  Link Discord
                </Button>
              ),
            },
            { title: "Delete account", value: "Your keys stop working at once.", action: <DeleteAccount /> },
          ]}
        />
      </Section>
    </>
  )
}
