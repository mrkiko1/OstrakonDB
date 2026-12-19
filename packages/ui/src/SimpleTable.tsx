import { Table } from "@heroui/react"
import type { ReactNode } from "react"

export type Row = { id: string; cells: ReactNode[] }

/** A HeroUI table from plain rows. The first column names the row for screen readers. */
export function SimpleTable({ label, columns, rows }: { label: string; columns: string[]; rows: Row[] }) {
  return (
    <Table>
      <Table.ScrollContainer>
        <Table.Content aria-label={label}>
          <Table.Header>
            {columns.map((column, i) => (
              <Table.Column key={column} isRowHeader={i === 0}>
                {column}
              </Table.Column>
            ))}
          </Table.Header>
          <Table.Body>
            {rows.map((row) => (
              <Table.Row key={row.id} id={row.id}>
                {row.cells.map((cell, i) => (
                  <Table.Cell key={columns[i]} className="whitespace-nowrap">
                    {cell}
                  </Table.Cell>
                ))}
              </Table.Row>
            ))}
          </Table.Body>
        </Table.Content>
      </Table.ScrollContainer>
    </Table>
  )
}
