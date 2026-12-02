import laravel from "laravel-vite-plugin";
import { defineConfig } from "vite";

// Astro'nun derlediği CSS/JS'in karşılığı. Çıktı public/build/, adresleri `vite()` helper'ı manifest'ten okur.
export default defineConfig({
  plugins: [
    laravel({
      input: [
        "resources/css/site.css",
        "resources/css/social.css",
        "resources/js/base.ts",
        "resources/js/post.ts",
        "resources/js/contact.ts",
        "resources/css/odalar.css",
        "resources/js/odalar.ts",
        "resources/css/notfound.css",
        "resources/js/notfound.ts",
        "resources/css/links.css",
        "resources/js/links.ts",
        "resources/css/short.css",
        "resources/js/short.ts",
      ],
      refresh: ["resources/views/**"],
      detectTls: false,
    }),
  ],
});
