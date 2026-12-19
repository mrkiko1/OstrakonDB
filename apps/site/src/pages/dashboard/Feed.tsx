import { Button, buttonVariants, Chip, toast } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { agoInSentence, count, Failed, Pending, Section, SettingRows, TitleRow, useLoad } from "@ostrakondb/ui"
import { Link } from "@tanstack/react-router"
import { useMe } from "../../lib/me"

const copy = (text: string) =>
  navigator.clipboard.writeText(text).then(
    () => toast.success("Copied"),
    () => toast.danger("Your browser blocked copying. Select the text and copy it by hand."),
  )

export function Feed() {
  const { me } = useMe()
  const feed = useLoad(() => must(site.GET("/site/feed")), [])
  const manifest = `${location.origin}/v1/feed/manifest`
  return (
    <>
      <TitleRow title="Feed" />
      <Section title="Connection">
        {feed.error ? (
          <Failed message={messageOf(feed.error)} onRetry={feed.reload} />
        ) : !feed.data ? (
          <Pending height={260} />
        ) : (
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
              {
                title: "Latest change",
                value:
                  feed.data.latest === 0 ? "Nothing is published yet" : `Number ${count(feed.data.latest)}, published ${agoInSentence(feed.data.published_at)}`,
              },
              {
                title: "Signing key",
                value: `Ed25519, id ${feed.data.key_id}: ${feed.data.public_key}`,
                action: (
                  <Button variant="secondary" onPress={() => copy(feed.data?.public_key ?? "")}>
                    Copy
                  </Button>
                ),
              },
              {
                title: "Live stream",
                value: me.limits.stream ? "Open: connect to /v1/feed/stream with your key." : "New entries arrive the moment they are confirmed.",
                action: me.limits.stream ? undefined : (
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
        )}
      </Section>
    </>
  )
}
