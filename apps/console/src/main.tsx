import { Toast } from "@heroui/react"
import { startPage } from "@ostrakondb/ui"
import { RouterProvider } from "@tanstack/react-router"
import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import { router } from "./router"
import "./styles.css"

const root = document.getElementById("root")
if (!root) throw new Error("index.html has no #root")

startPage()
createRoot(root).render(
  <StrictMode>
    <Toast.Provider />
    <RouterProvider router={router} />
  </StrictMode>,
)
