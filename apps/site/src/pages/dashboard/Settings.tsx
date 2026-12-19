import { Button, toast } from "@heroui/react"
import { Section, SettingRows, TitleRow } from "@ostrakondb/ui"
import { account } from "../../lib/sample"

const later = () => toast("This needs the API, which is not built yet.")

export function Settings() {
  return (
    <>
      <TitleRow title="Settings" />
      <Section title="Account">
        <SettingRows
          rows={[
            { title: "Email", value: account.email },
            {
              title: "Password",
              value: "Changed 2 December",
              action: (
                <Button variant="secondary" onPress={later}>
                  Change
                </Button>
              ),
            },
            {
              title: "Delete account",
              value: "Your keys stop working at once.",
              action: (
                <Button variant="danger-soft" onPress={later}>
                  Delete
                </Button>
              ),
            },
          ]}
        />
      </Section>
    </>
  )
}
