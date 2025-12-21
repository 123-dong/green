import { defineConfig } from "vite";
import preact from "@preact/preset-vite";
import tailwindcss from "@tailwindcss/vite";
import path from "path";

export default defineConfig({
  plugins: [preact(), tailwindcss()],
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
  server: {
    port: 5173,
    // host: true,
    // allowedHosts: [".trycloudflare.com"],
    // hmr: {
    //   clientPort: 443,
    // },
    proxy: {
      "/api": {
        target: "http://localhost:3333",
        secure: false,
        changeOrigin: true,
      },
    },
  },
});
