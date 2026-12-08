# sl33pii-web

My personal site, built with [Zola](https://www.getzola.org) and deployed to GitHub Pages.

```sh
zola serve   # preview at http://127.0.0.1:1111
zola build   # output in public/
```

- `content/_index.md`: the intro on the home page.
- `content/projects/*.md`: one file per project. `weight` sets the order; `extra.repo`,
  `extra.lang` and `extra.image` fill in the card and the project page.
- `templates/` and `static/style.css`: layout and styling.

Pushing to `main` runs `.github/workflows/deploy.yml`, which builds the site and
publishes it.
