import solid from "@solidjs/vite-plugin";
import { defineConfig } from "vite";

export default defineConfig({
  // The Content-Security-Policy blocks data: URLs.
  build: { assetsInlineLimit: 0 },
  plugins: [solid()],
});
