import { Link } from "@tanstack/react-router"

export function Brand({ area = "by Keroku" }: { area?: string }) {
  return (
    <Link to="/" className="flex items-baseline gap-2">
      <span className="text-xl font-medium tracking-[-0.015em] text-link">OstrakonDB</span>
      <span className="text-sm text-muted max-[400px]:hidden">{area}</span>
    </Link>
  )
}
