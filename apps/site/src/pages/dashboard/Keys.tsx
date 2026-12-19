import { TitleRow } from "@ostrakondb/ui"
import { KeyTable } from "./KeyTable"
import { NewKey } from "./NewKey"

export function Keys() {
  return (
    <>
      <TitleRow title="API keys" action={<NewKey />} />
      <KeyTable />
      <p className="text-muted">Limits count for your whole account, so more keys do not raise them.</p>
    </>
  )
}
