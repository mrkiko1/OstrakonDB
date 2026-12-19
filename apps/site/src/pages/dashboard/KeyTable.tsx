import { Button, toast } from "@heroui/react"
import { SimpleTable } from "@ostrakondb/ui"
import { keys } from "../../lib/sample"

export function KeyTable() {
  return (
    <SimpleTable
      label="API keys"
      columns={["Name", "Key", "Created", "Last used", "Actions"]}
      rows={keys.map((k) => ({
        id: k.id,
        cells: [
          k.name,
          k.key,
          k.created,
          k.used,
          <Button key="revoke" size="sm" variant="danger-soft" onPress={() => toast("Revoking needs the API, which is not built yet.")}>
            Revoke
          </Button>,
        ],
      }))}
    />
  )
}
