//! Static site generator for sl33pii-web.
//!
//! Reads `site.toml`, `content/` and `static/`, and writes the finished site
//! to `public/`. Run with `cargo run`, optionally `-- --base-url <url>`.

use std::{env, fs, path::Path};

use anyhow::{Context, Result, bail};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use pulldown_cmark::{Options, Parser};
use serde::Deserialize;

const OUT_DIR: &str = "public";

#[derive(Deserialize)]
struct Site {
    base_url: String,
    title: String,
    description: String,
    github: String,
}

impl Site {
    /// Absolute URL for a path inside the site, e.g. `url("projects/")`.
    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.base_url, path)
    }

    /// URL for an image: remote URLs pass through, anything else is a path
    /// under `static/`.
    fn asset(&self, src: &str) -> String {
        if src.starts_with("https://") || src.starts_with("http://") {
            src.to_owned()
        } else {
            self.url(src)
        }
    }
}

#[derive(Deserialize)]
struct FrontMatter {
    title: String,
    description: String,
    weight: i32,
    #[serde(default)]
    extra: Extra,
}

#[derive(Deserialize, Default)]
struct Extra {
    repo: Option<String>,
    lang: Option<String>,
    /// Main image at the top of the project page.
    image: Option<String>,
    image_alt: Option<String>,
    /// Small image shown on the project's card.
    thumb: Option<String>,
    /// Gallery shown below the text of the project page.
    #[serde(default)]
    screenshots: Vec<Screenshot>,
}

#[derive(Deserialize)]
struct Screenshot {
    src: String,
    alt: String,
}

struct Project {
    slug: String,
    meta: FrontMatter,
    /// Body rendered from Markdown to HTML.
    body: String,
}

fn main() -> Result<()> {
    let mut site: Site = toml::from_str(&read("site.toml")?).context("parsing site.toml")?;
    if let Some(base_url) = base_url_arg()? {
        site.base_url = base_url;
    }
    site.base_url = site.base_url.trim_end_matches('/').to_owned();

    let intro = markdown(&read("content/intro.md")?);
    let projects = load_projects("content/projects")?;

    let out = Path::new(OUT_DIR);
    if out.exists() {
        fs::remove_dir_all(out).context("clearing public/")?;
    }
    copy_dir(Path::new("static"), out)?;

    write(out.join("index.html"), home(&site, &intro, &projects))?;
    write(out.join("404.html"), not_found(&site))?;
    write(
        out.join("projects/index.html"),
        project_index(&site, &projects),
    )?;
    for project in &projects {
        let path = out.join("projects").join(&project.slug).join("index.html");
        write(path, project_page(&site, project))?;
    }

    println!("Built {} project pages into {OUT_DIR}/", projects.len());
    Ok(())
}

/// Returns the value of `--base-url <url>` if it was passed.
fn base_url_arg() -> Result<Option<String>> {
    let mut args = env::args().skip(1);
    let mut base_url = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--base-url" => base_url = Some(args.next().context("--base-url needs a value")?),
            other => bail!("unknown argument `{other}` (expected --base-url <url>)"),
        }
    }
    Ok(base_url)
}

// --- Content -----------------------------------------------------------------

fn load_projects(dir: &str) -> Result<Vec<Project>> {
    let mut projects = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("reading {dir}"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let name = path.display().to_string();
        let source = read(&name)?;
        let (front, body) = split_front_matter(&source)
            .with_context(|| format!("{name}: missing +++ front matter"))?;
        let meta = toml::from_str(front).with_context(|| format!("{name}: bad front matter"))?;
        let slug = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .with_context(|| format!("{name}: file name is not valid UTF-8"))?
            .to_owned();
        projects.push(Project {
            slug,
            meta,
            body: markdown(body),
        });
    }
    projects.sort_by(|a, b| (a.meta.weight, &a.slug).cmp(&(b.meta.weight, &b.slug)));
    Ok(projects)
}

/// Splits `+++\n<toml>\n+++\n<body>` into its TOML and Markdown halves.
fn split_front_matter(source: &str) -> Option<(&str, &str)> {
    let rest = source.strip_prefix("+++")?;
    let (front, body) = rest.split_once("\n+++")?;
    Some((front, body))
}

fn markdown(source: &str) -> String {
    let parser = Parser::new_ext(
        source,
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
    );
    let mut out = String::new();
    pulldown_cmark::html::push_html(&mut out, parser);
    out
}

// --- Pages -------------------------------------------------------------------

fn layout(site: &Site, title: &str, description: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                meta name="description" content=(description);
                link rel="stylesheet" href=(site.url("style.css"));
            }
            body {
                header.site-header {
                    a.brand href=(site.url("")) { (site.title) }
                    nav {
                        a href=(site.url("projects/")) { "projects" }
                        a href=(site.github) { "github" }
                    }
                }
                main { (content) }
                footer.site-footer {
                    "Built with Rust and "
                    a href="https://maud.lambda.xyz" { "Maud" }
                    "."
                }
            }
        }
    }
}

fn home(site: &Site, intro: &str, projects: &[Project]) -> Markup {
    let content = html! {
        section.intro { (PreEscaped(intro)) }
        h2 { "Projects" }
        (project_list(site, projects))
        p.more {
            a href={ (site.github) "?tab=repositories" } { "More on GitHub →" }
        }
    };
    layout(site, &site.title, &site.description, content)
}

fn project_index(site: &Site, projects: &[Project]) -> Markup {
    let content = html! {
        h1 { "Projects" }
        (project_list(site, projects))
    };
    let title = format!("Projects · {}", site.title);
    layout(site, &title, &site.description, content)
}

fn project_list(site: &Site, projects: &[Project]) -> Markup {
    html! {
        ul.projects {
            @for project in projects {
                li {
                    a.card href=(project_url(site, project)) {
                        @if let Some(thumb) = &project.meta.extra.thumb {
                            // Decorative: the title right below names the project.
                            img.card-thumb src=(site.asset(thumb)) alt="" loading="lazy";
                        }
                        span.card-head {
                            span.card-title { (project.meta.title) }
                            @if let Some(lang) = &project.meta.extra.lang {
                                span.lang { (lang) }
                            }
                        }
                        span.card-desc { (project.meta.description) }
                    }
                }
            }
        }
    }
}

fn project_page(site: &Site, project: &Project) -> Markup {
    let meta = &project.meta;
    let content = html! {
        article.project {
            h1 { (meta.title) }
            p.lead { (meta.description) }
            p.meta {
                @if let Some(lang) = &meta.extra.lang {
                    span.lang { (lang) }
                }
                @if let Some(repo) = &meta.extra.repo {
                    a href=(repo) { "Source on GitHub →" }
                }
            }
            @if let Some(image) = &meta.extra.image {
                @let alt = match &meta.extra.image_alt {
                    Some(alt) => alt.clone(),
                    None => format!("{} in use", meta.title),
                };
                img.shot src=(site.asset(image)) alt=(alt);
            }
            (PreEscaped(&project.body))
            @if !meta.extra.screenshots.is_empty() {
                h2 { "Screenshots" }
                div.gallery {
                    @for shot in &meta.extra.screenshots {
                        figure {
                            a href=(site.asset(&shot.src)) {
                                img src=(site.asset(&shot.src)) alt=(shot.alt) loading="lazy";
                            }
                            figcaption { (shot.alt) }
                        }
                    }
                }
            }
        }
        p.more {
            a href=(site.url("projects/")) { "← All projects" }
        }
    };
    let title = format!("{} · {}", meta.title, site.title);
    layout(site, &title, &meta.description, content)
}

fn not_found(site: &Site) -> Markup {
    let content = html! {
        h1 { "404" }
        p {
            "Nothing here. "
            a href=(site.url("")) { "Back home" }
            "."
        }
    };
    let title = format!("Not found · {}", site.title);
    layout(site, &title, &site.description, content)
}

fn project_url(site: &Site, project: &Project) -> String {
    site.url(&format!("projects/{}/", project.slug))
}

// --- Files -------------------------------------------------------------------

fn read(path: &str) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {path}"))
}

fn write(path: impl AsRef<Path>, page: Markup) -> Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    fs::write(path, page.into_string()).with_context(|| format!("writing {}", path.display()))
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
    for entry in fs::read_dir(from).with_context(|| format!("reading {}", from.display()))? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)
                .with_context(|| format!("copying {}", entry.path().display()))?;
        }
    }
    Ok(())
}
