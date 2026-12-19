import { Button, buttonVariants, Chip, toast } from "@heroui/react"
import { Section, SettingRows, TitleRow } from "@ostrakondb/ui"
import { Link } from "@tanstack/react-router"

const manifest = "https://api.ostrakondb.example/v1/feed/manifest"

const copy = (text: string) =>
  navigator.clipboard.writeText(text).then(
    () => toast.success("Copied"),
    () => toast.danger("Your browser blocked copying. Select the address and copy it by hand."),
  )

export function Feed() {
  return (
    <>
      <TitleRow title="Feed" />
      <Section title="Connection">
        <SettingRows
          rows={[
            {
              title: "Manifest address",
              value: manifest,
              action: (
                <Button variant="secondary" onPress={() => copy(manifest)}>
                  Copy
                </Button>
              ),
            },
            { title: "Latest change", value: "Number 4,212, published 12 minutes ago" },
            { title: "Signing key", value: "Published with the first feed." },
            {
              title: "Live stream",
              value: "New entries arrive the moment they are confirmed.",
              action: (
                <>
                  <Chip variant="soft">Partner</Chip>
                  <Link to="/dashboard/plan" className={buttonVariants({ variant: "secondary" })}>
                    See plans
                  </Link>
                </>
              ),
            },
          ]}
        />
      </Section>
    </>
  )
}
