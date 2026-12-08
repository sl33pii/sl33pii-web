# sl33pii-web

My personal site. The generator is a small Rust program: Markdown goes through
[pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark), the HTML comes from
[Maud](https://maud.lambda.xyz) templates, and the result is deployed to GitHub Pages.

```sh
cargo run   # writes the site to public/
```

Links are absolute, so to preview locally build against a local address and serve it:

```sh
cargo run -- --base-url http://127.0.0.1:8000
python3 -m http.server -d public
```

- `site.toml`: title, description and base URL.
- `content/intro.md`: the intro on the home page.
- `content/projects/*.md`: one file per project. `weight` sets the order; `extra.repo`,
  `extra.lang` and `extra.image` fill in the card and the project page, `extra.thumb` is
  the picture on the card, and each `[[extra.screenshots]]` entry (`src`, `alt`) adds to
  the gallery. Image paths that are not URLs are looked up under `static/`.
- `src/main.rs`: the generator and every template.
- `static/`: copied to the site as is; `style.css` lives here.

Pushing to `main` runs `.github/workflows/deploy.yml`, which builds the site and
publishes it. Pull requests run the build only.
