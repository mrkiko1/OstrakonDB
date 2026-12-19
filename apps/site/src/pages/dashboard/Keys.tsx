import { must, site } from "@ostrakondb/client"
import { TitleRow, useLoad } from "@ostrakondb/ui"
import { KeyTable } from "./KeyTable"
import { NewKey } from "./NewKey"

export function Keys() {
  const keys = useLoad(() => must(site.GET("/site/keys")), [])
  return (
    <>
      <TitleRow title="API keys" action={<NewKey onMade={keys.reload} />} />
      <KeyTable keys={keys} />
      <p className="text-muted">Limits count for your whole account, so more keys do not raise them.</p>
    </>
  )
}
