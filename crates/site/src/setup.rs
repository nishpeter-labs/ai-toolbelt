//! From download to first answer (`/local/setup`): the steps for a model, a way of running it and a system.
use crate::{
    bits::{address, encode, fold_with, icon, settings, term},
    frame::{Page, Section},
    icon::Icon,
    local_answers::{SETUP_FIXES, SETUP_PROMPT},
    local_kit::{checked_line, local_mark},
    local_page::rich,
    marks::tool_mark,
};
use facts::{Build, DATES, Format, LOCAL_MODELS, LOCAL_TOOLS, LocalModel, LocalTool, Runtime};
use maud::{Html, html};
use rules::{local::gb, say, words::date};

const DEFAULT_MODEL: &str = "qwen3-5-4b";
#[derive(Clone, Copy, PartialEq)]
pub enum Path {
    App,
    Cli,
    Server,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Os {
    Mac,
    Windows,
    Linux,
}
impl Path {
    fn word(self) -> &'static str {
        match self {
            Path::App => "app",
            Path::Cli => "cli",
            Path::Server => "server",
        }
    }
}
impl Os {
    fn word(self) -> &'static str {
        match self {
            Os::Mac => "mac",
            Os::Windows => "windows",
            Os::Linux => "linux",
        }
    }
}

#[derive(Clone)]
pub struct Setup {
    pub model: Option<&'static LocalModel>,
    asked_model: bool,
    build: Option<String>,
    from: Option<String>,
    /// The address as it came, kept while it points at something that's gone, so a reload explains it again.
    raw: String,
    pub path: Path,
    chosen: bool,
    requested: Option<Runtime>,
    preferred: Option<Path>,
    pub os: Os,
    os_set: bool,
}
fn sorted(m: &LocalModel) -> Vec<&'static Build> {
    let mut all: Vec<&'static Build> = LOCAL_MODELS
        .iter()
        .find(|x| x.id == m.id)
        .map_or(vec![], |x| x.builds.0.iter().collect());
    rules::sort(&mut all, |a, b| a.pref.total_cmp(&b.pref));
    all
}
fn hf(repo: Option<facts::Text>) -> Option<&'static str> {
    let r = repo?.0.strip_prefix("https://huggingface.co/")?;
    (r.split('/').count() == 2).then_some(r)
}
fn quant(b: &Build) -> &'static str {
    b.tag.map_or(b.quant.0, |t| t.0)
}

impl Setup {
    pub fn read(query: &str) -> Setup {
        let set = settings(query);
        let get = |k: &str| set.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        let model = get("model").and_then(|id| LOCAL_MODELS.iter().find(|m| m.id == id));
        let from = get("from").map(String::from);
        let from_set = settings(from.as_deref().unwrap_or(""));
        let rt = from_set
            .iter()
            .find(|(k, _)| k == "rt")
            .and_then(|(_, v)| Runtime::from_word(v));
        let preferred = match rt {
            Some(Runtime::LmStudio) => Some(Path::App),
            Some(Runtime::Ollama) => Some(Path::Cli),
            Some(Runtime::LlamaCpp) => Some(Path::Server),
            _ => None,
        };
        let explicit = match get("path") {
            Some("app") => Some(Path::App),
            Some("cli") => Some(Path::Cli),
            Some("server") => Some(Path::Server),
            _ => None,
        };
        let os_word = get("os")
            .map(String::from)
            .or_else(|| from_set.iter().find(|(k, _)| k == "os").map(|(_, v)| v.clone()));
        let os = match os_word.as_deref() {
            Some("windows") => Some(Os::Windows),
            Some("linux") => Some(Os::Linux),
            Some("mac") => Some(Os::Mac),
            _ => None,
        };
        let mut s = Setup {
            raw: query.trim_start_matches('?').to_string(),
            model,
            asked_model: get("model").is_some(),
            build: get("build").map(String::from),
            from,
            path: Path::App,
            chosen: explicit.is_some(),
            requested: rt,
            preferred,
            os: os.unwrap_or(Os::Mac),
            os_set: os.is_some(),
        };
        // Start on the easiest path this model has: the desktop app when it has a build for it, then Ollama.
        s.path = explicit.or(preferred).unwrap_or(if s.app_build().is_some() {
            Path::App
        } else if s.ollama_build().is_some() || s.gguf_build().is_some() {
            Path::Cli
        } else {
            Path::Server
        });
        s
    }
    fn the_model(&self) -> &'static LocalModel {
        self.model
            .or_else(|| LOCAL_MODELS.iter().find(|m| m.id == DEFAULT_MODEL))
            .unwrap_or(&LOCAL_MODELS[0])
    }
    fn builds(&self) -> Vec<&'static Build> {
        sorted(self.the_model())
    }
    fn chosen_build(&self) -> Option<&'static Build> {
        let all = self.builds();
        self.build
            .as_ref()
            .and_then(|id| all.iter().find(|b| b.id == id.as_str()).copied())
            .or(all.first().copied())
    }
    fn direct(&self) -> bool {
        self.chosen_build()
            .is_some_and(|b| hf(b.repo).is_some() && b.format == Format::Gguf && b.runtimes.contains(&Runtime::Ollama))
    }
    fn ollama_build(&self) -> Option<&'static Build> {
        match self.chosen_build() {
            Some(b) if b.ollama_tag.is_some() => Some(b),
            _ if self.direct() => None,
            _ => self.builds().into_iter().find(|b| b.ollama_tag.is_some()),
        }
    }
    /// For the desktop app: the chosen build if it is a plain GGUF, else the model's first.
    fn app_build(&self) -> Option<&'static Build> {
        let ok = |b: &Build| b.format == Format::Gguf && b.needs.is_none() && b.runtimes.contains(&Runtime::LmStudio);
        self.chosen_build()
            .filter(|b| ok(b))
            .or_else(|| self.builds().into_iter().find(|b| ok(b)))
    }
    fn gguf_build(&self) -> Option<&'static Build> {
        self.chosen_build()
            .filter(|b| b.format == Format::Gguf && b.repo.is_some())
            .or_else(|| {
                self.builds()
                    .into_iter()
                    .find(|b| b.format == Format::Gguf && b.repo.is_some() && b.needs.is_none())
            })
    }
    fn back(&self) -> Vec<(String, String)> {
        settings(self.from.as_deref().unwrap_or(""))
            .into_iter()
            .filter(|(k, _)| {
                ["pc", "mem", "task", "os", "ctx", "rt", "hw", "res", "chip", "example"].contains(&k.as_str())
            })
            .collect()
    }
    pub fn query(&self) -> String {
        let mut q: Vec<String> = vec![];
        if let Some(m) = self.model {
            q.push(say!("model=", m.id.0));
        }
        if let Some(b) = &self.build {
            q.push(say!("build=", encode(b)));
        }
        if let Some(f) = &self.from {
            q.push(say!("from=", encode(f)));
        }
        if self.chosen || (self.requested.is_none() && (self.path != Path::App || self.model.is_some())) {
            q.push(say!("path=", self.path.word()));
        }
        if self.os != Os::Mac || self.os_set || self.from.is_some() {
            q.push(say!("os=", self.os.word()));
        }
        q.join("&")
    }
    pub fn address(&self) -> String {
        address(
            "/local/setup",
            &if self.problem().is_some() {
                self.raw.clone()
            } else {
                self.query()
            },
        )
    }
    pub fn change(&mut self, k: &str, v: &str) -> bool {
        match k {
            "path" => {
                self.chosen = true;
                self.path = match v {
                    "cli" => Path::Cli,
                    "server" => Path::Server,
                    _ => Path::App,
                }
            }
            "os" => {
                self.os_set = true;
                self.os = match v {
                    "windows" => Os::Windows,
                    "linux" => Os::Linux,
                    _ => Os::Mac,
                }
            }
            _ => return false,
        }
        true
    }
    fn problem(&self) -> Option<&'static str> {
        if self.asked_model && self.model.is_none() {
            return Some("This model is no longer listed.");
        }
        if let Some(b) = &self.build
            && !sorted(self.the_model()).iter().any(|x| x.id == b.as_str())
        {
            return Some("This build is unavailable for the selected model.");
        }
        None
    }
}

/// A command with a button that copies it.
fn code(text: &str, label: &str) -> Html {
    html! {
        div.local-code {
            pre { code { (text) } }
            button.btn.btn-sm
                type="button"
                data-do="copy"
                data-copy=(text)
                data-said="Copied"
                aria-label={ "Copy " (label) } {
                (icon(Icon::Copy, 12))
                " Copy"
            }
        }
    }
}
/// A laptop showing what the visitor is about to type or click.
fn screen(path: Path, model: &str, command: &str, size: Option<String>) -> Html {
    html! {
        div.setup-screen aria-hidden="true" {
            div.setup-display data-theme="dark" {
                p.setup-bar { i {} i {} i {} span { (if path == Path::App {"LM Studio"} else {"Terminal"}) } }
                @if path == Path::App {
                    p.setup-search { (model) }
                    p.setup-found {
                        strong { (model) }
                        span { (size.unwrap_or_else(|| "Choose a size that fits".into())) }
                        em { "Download" }
                    }
                } @else {
                    p.setup-line { b { "$" } " " (command) }
                    @if path == Path::Cli {
                        p.setup-line { b { ">>>" } " " (SETUP_PROMPT) u {} }
                    } @else {
                        p.setup-line.is-quiet { "http://127.0.0.1:8080" u {} }
                    }
                }
            }
            div.setup-base {}
        }
    }
}
fn ext(url: &str, words: &str) -> Html {
    html! { a href=(url) target="_blank" rel="noopener noreferrer" { (words) } }
}

pub fn view(s: &Setup) -> Html {
    let m = s.the_model();
    if let Some(p) = s.problem() {
        let back: String = s
            .back()
            .into_iter()
            .map(|(k, v)| say!(k, "=", encode(&v)))
            .collect::<Vec<_>>()
            .join("&");
        return html! {
            section.container.page-hero.setup-unavailable {
                h1.page-title { "Choose another build" }
                p.page-lead role="status" { (p) }
                a.btn.btn-primary href={ "/local/models" @if s.model.is_some() { "/" (m.id.0) } "?" (back) } {
                    (if s.model.is_some() {"Check available builds"} else {"Browse local models"})
                }
            }
        };
    }
    let chosen = s.chosen_build();
    let (app, ollama, gguf) = (s.app_build(), s.ollama_build(), s.gguf_build());
    let actual = match s.path {
        Path::App => app,
        Path::Cli => ollama.or(gguf),
        Path::Server => gguf,
    };
    let needs_choice = s.requested.is_some()
        && !s.chosen
        && (s.preferred.is_none() || actual.is_none() || actual.map(|a| a.id) != chosen.map(|c| c.id));
    let mut back = s.back();
    if s.from.is_some() {
        back.retain(|(k, _)| k != "os");
        back.push(("os".into(), s.os.word().into()));
    }
    let back_q: String = back
        .iter()
        .map(|(k, v)| say!(k, "=", encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    let with_task = |task: &str| {
        let mut b: Vec<String> = back
            .iter()
            .filter(|(k, _)| k != "task")
            .map(|(k, v)| say!(k, "=", encode(v)))
            .collect();
        b.push(say!("task=", task));
        say!("/local?", b.join("&"))
    };
    let mut fallback = say!("model=", DEFAULT_MODEL, "&path=cli&os=", s.os.word());
    if s.from.is_some() {
        fallback += &say!("&from=", encode(&back_q));
    }
    let ollama_cmd = match (ollama, gguf) {
        (Some(b), _) => b.ollama_tag.map(|t| say!("ollama run ", t.0)),
        (None, Some(g)) if hf(g.repo).is_some() && g.runtimes.contains(&Runtime::Ollama) => {
            Some(say!("ollama run hf.co/", hf(g.repo).unwrap_or(""), ":", quant(g)))
        }
        _ => None,
    };
    let ollama_size = ollama.and_then(|b| b.download_gb).or(gguf.and_then(|b| b.download_gb));
    let vllm_repo = m
        .card
        .strip_prefix("https://huggingface.co/")
        .filter(|r| r.split('/').count() == 2);
    let agent_tag = |fallback: &'static str| {
        if s.model.is_some() {
            ollama.and_then(|b| b.ollama_tag).map_or(fallback, |t| t.0)
        } else {
            fallback
        }
    };
    let server_cmd = match gguf.and_then(|g| hf(g.repo).map(|r| (r, quant(g)))) {
        Some((r, q)) => say!(
            "llama-server -hf ",
            r,
            ":",
            q,
            " -c 8192 -ngl 99 --host 127.0.0.1 --port 8080"
        ),
        None => "llama-server -m ./your-model.gguf -c 8192 -ngl 99 --host 127.0.0.1 --port 8080".into(),
    };
    let test_curl = say!(
        "curl http://127.0.0.1:8080/v1/chat/completions -H \"Content-Type: application/json\" -d \
            '{\"messages\":[{\"role\":\"user\",\"content\":\"",
        SETUP_PROMPT,
        "\"}]}'"
    );
    let all_commands = match s.path {
        Path::Cli => ollama_cmd.as_ref().map(|c| say!(c, "\nollama ps")),
        Path::Server => Some(say!(server_cmd, "\n", test_curl)),
        Path::App => None,
    };
    let details = {
        let mut d = back_q.clone();
        if let Some(b) = &s.build {
            if !d.is_empty() {
                d.push('&');
            }
            d += &say!("build=", encode(b));
        }
        d
    };
    let pressed = |on: bool| if on { "true" } else { "false" };
    let mark = |id: &str, name: &str| local_mark(tool_mark(id), name, "xs");
    let test_step = match s.path {
        Path::Server => {
            if s.os == Os::Linux && vllm_repo.is_some() {
                4
            } else {
                3
            }
        }
        _ => 4,
    };
    html! {
        section.page-hero {
            div.container {
                div.hero-split {
                    div {
                        @if s.from.is_some() {
                            a.text-link.local-back href={ "/local?" (back_q) } {
                                (icon(Icon::ArrowLeft, 14))
                                " Back to your results"
                            }
                        }
                        h1.page-title {
                            @if s.model.is_some() { "Set up " (m.name.0) } @else { "Run your first local model" }
                        }
                        p.local-answer {
                            @if s.model.is_none() && s.path == Path::App && !needs_choice {
                                "The easiest way to run AI on your own computer: install "
                                (ext("https://lmstudio.ai", "LM Studio"))
                                ", download "
                                (m.name.0)
                                " from its Discover tab, then send it a test message. After the download it works "
                                "offline."
                            } @else if s.model.is_none() && s.path == Path::Cli && !needs_choice {
                                "The quickest way to run AI on your own computer: install "
                                (ext("https://ollama.com/download", "Ollama"))
                                ", run "
                                code { (ollama_cmd.as_deref().unwrap_or("ollama run qwen3.5:4b")) }
                                " to download and start "
                                (m.name.0)
                                ", then send it a test message. After the download it works offline."
                            } @else {
                                "Choose your software and operating system, follow the steps, then test the model with "
                                "a short message."
                            }
                            @if s.model.is_none() {
                                " We use "
                                (m.name.0)
                                " as the example because it fits almost any computer."
                            }
                        }
                        div.setup-pick {
                            span #h-path { "How you’ll run it" }
                            div.directory-order role="group" aria-labelledby="h-path" {
                                @for (p, label) in [
                                    (Path::App, "Desktop app"),
                                    (Path::Cli, "Command line"),
                                    (Path::Server, "Local server"),
                                ] {
                                    button
                                        type="button"
                                        aria-pressed=(pressed(!needs_choice && s.path == p))
                                        data-set={ "path=" (p.word()) } {
                                        (label)
                                    }
                                }
                            }
                            span #h-os { "Your system" }
                            div.directory-order role="group" aria-labelledby="h-os" {
                                @for (o, label) in [(Os::Mac, "Mac"), (Os::Windows, "Windows"), (Os::Linux, "Linux")] {
                                    button
                                        type="button"
                                        aria-pressed=(pressed(s.os == o))
                                        data-set={ "os=" (o.word()) } {
                                        (label)
                                    }
                                }
                            }
                        }
                        @if let Some(c) = chosen {
                            p.local-chosen {
                                "You’ll download "
                                strong { (c.label.0) }
                                @if let Some(g) = c.download_gb { ", " (gb(g)) " GB" }
                                ". "
                                a href={ "/local/models/" (m.id.0) "?" (details) } { "All builds" }
                                @if let Some(a) = actual.filter(|a| !needs_choice && a.id != c.id) {
                                    span role="status" {
                                        " This guide uses a different build, "
                                        (a.label.0)
                                        ". Recheck memory before downloading."
                                    }
                                }
                            }
                        }
                    }
                    (screen(
                        s.path,
                        &m.name,
                        if s.path == Path::Server {
                            &server_cmd
                        } else {
                            ollama_cmd.as_deref().unwrap_or("ollama run …")
                        },
                        app.and_then(|b| b.download_gb.map(|g| say!(quant(b), ", ", gb(g), " GB"))),
                    ))
                }
            }
        }
        div.container {
            section aria-label="Setup steps" {
                @if needs_choice {
                    p role="status" {
                        "We don’t have "
                        (s.requested.map_or("", rules::local::runtime_name))
                        " instructions for this build. Choose another setup above or go back to your results."
                    }
                } @else {
                    h2.sr-only { "Setup steps" }
                    ol.local-steps {
                        @if s.path == Path::App {
                            li #step-1 {
                                h3.local-step-brand { (mark("lm-studio", "LM Studio")) " Install LM Studio" }
                                p {
                                    "Download it from "
                                    (ext("https://lmstudio.ai", "lmstudio.ai"))
                                    " and open it. "
                                    (match s.os {
                                        Os::Mac => "It needs an Apple silicon Mac. ",
                                        Os::Linux => "It ships as an AppImage on Linux. ",
                                        Os::Windows => "",
                                    })
                                    "Check the "
                                    (ext("https://lmstudio.ai/docs/app/system-requirements", "system requirements"))
                                    " first."
                                }
                            }
                            li #step-2 {
                                h3 { "Download the model" }
                                p {
                                    "In the Discover tab, search for "
                                    strong { (m.name.0) }
                                    @match app {
                                        Some(b) => {
                                            " and choose the "
                                            strong { (quant(b)) }
                                            " download"
                                            @if let Some(g) = b.download_gb { " (" (gb(g)) " GB)" }
                                            @if b.publisher != "As reported" && b.publisher != "Community" {
                                                ", published by "
                                                (b.publisher.split(" (").next().unwrap_or(""))
                                            }
                                            "."
                                        },
                                        None => ". Pick a build that leaves a few GB of memory free.",
                                    }
                                }
                            }
                            li #step-3 {
                                h3 { "Load it with a short context" }
                                p {
                                    "Keep the context length at 8K or below for the first run. You can raise it once "
                                    "it works."
                                }
                            }
                        }
                        @if s.path == Path::Cli {
                            li #step-1 {
                                h3.local-step-brand { (mark("ollama", "Ollama")) " Install Ollama" }
                                @if s.os == Os::Linux {
                                    p {
                                        "Follow the "
                                        (ext("https://docs.ollama.com/linux", "official Linux instructions"))
                                        ". Install your graphics driver first if you have an NVIDIA or AMD card."
                                    }
                                } @else {
                                    p {
                                        "Download the "
                                        (if s.os == Os::Mac {"Mac"} else {"Windows"})
                                        " app from "
                                        (ext("https://ollama.com/download", "ollama.com"))
                                        " and open it once."
                                    }
                                }
                            }
                            li #step-2 {
                                h3 { "Download and start the model" }
                                @match &ollama_cmd {
                                    Some(c) => {
                                        (code(c, "command"))
                                        p.local-hint {
                                            "The first run downloads "
                                            (ollama_size
                                                .map_or("the model".to_string(), |g| say!("about ", gb(g), " GB")))
                                            ". Use a tag without “cloud” in it: cloud tags run on Ollama’s servers, "
                                            "not your computer."
                                        }
                                    },
                                    None => {
                                        p {
                                            "There’s no Ollama build of "
                                            (m.name.0)
                                            " in our catalog yet. Try the desktop app or local server path, or start "
                                            "with "
                                            a href={ "/local/setup?" (fallback) } { "Qwen3.5-4B" }
                                            "."
                                        }
                                    },
                                }
                            }
                            li #step-3 {
                                h3 { "Check it’s using your graphics" }
                                (code("ollama ps", "command"))
                                p.local-hint {
                                    "The PROCESSOR column should say “100% GPU”. A CPU share means part of the model "
                                    "didn’t fit and it will be slower."
                                }
                            }
                        }
                        @if s.path == Path::Server {
                            li #step-1 {
                                h3.local-step-brand { (mark("llama-cpp", "llama.cpp")) " Get llama.cpp" }
                                p {
                                    "Download a release for your system from "
                                    (ext("https://github.com/ggml-org/llama.cpp/releases", "GitHub"))
                                    (if s.os == Os::Mac {
                                        " or install it with Homebrew (brew install llama.cpp)"
                                    } else {
                                        ""
                                    })
                                    ". Pick the build that matches your graphics (CUDA for NVIDIA, Vulkan or ROCm for "
                                    "AMD, Metal on a Mac)."
                                }
                            }
                            li #step-2 {
                                h3 { "Start a server on this computer only" }
                                (code(&server_cmd, "command"))
                                p.local-hint {
                                    "127.0.0.1 keeps it on this computer. -c sets the context, -ngl 99 puts every "
                                    "layer on the graphics card."
                                }
                            }
                            @if let (Os::Linux, Some(repo)) = (s.os, vllm_repo) {
                                li #step-3 {
                                    h3.local-step-brand {
                                        (mark("vllm", "vLLM"))
                                        " Or serve it with vLLM (Linux, NVIDIA)"
                                    }
                                    (code(
                                        &say!(
                                            "vllm serve ",
                                            repo,
                                            " --host 127.0.0.1 --port 8000 --max-model-len 8192"
                                        ),
                                        "command",
                                    ))
                                    p.local-hint {
                                        "vLLM loads the publisher’s full weights, which need far more memory than a "
                                        "4-bit build. See the "
                                        (ext("https://docs.vllm.ai/", "vLLM docs"))
                                        "."
                                    }
                                }
                            }
                        }
                        li.local-step-test id={ "step-" (test_step) } {
                            h3 { (icon(Icon::CircleCheck, 16)) " Run the quick test" }
                            @if s.path == Path::Server {
                                (code(&test_curl, "test request"))
                            } @else {
                                p { "Send this message: " q { (SETUP_PROMPT) } }
                            }
                            p {
                                strong { "It works if" }
                                " the answer says 7 and gives a sensible sentence. If it’s very slow or won’t load, "
                                "choose a smaller build. Then raise the context or add tools."
                            }
                        }
                    }
                    @if let Some(all) = &all_commands {
                        button.btn.local-copy-all
                            type="button"
                            data-do="copy"
                            data-copy=(all)
                            data-said="Copied every command for this path" {
                            (icon(Icon::Copy, 15))
                            " Copy all commands"
                        }
                    }
                }
            }
            section.band aria-labelledby="h-trouble" {
                div.section-head {
                    div {
                        h2 #h-trouble { "Something’s not right?" }
                        p { "The usual fixes, in the order to try them." }
                    }
                }
                div.local-faq {
                    @for (i, (q, a)) in SETUP_FIXES.iter().enumerate() {
                        details {
                            summary { (q) }
                            p {
                                (rich(a))
                                @if i == 0 {
                                    " "
                                    a
                                        href=(if back_q.is_empty() {
                                            "/local".to_string()
                                        } else {
                                            say!("/local?", back_q)
                                        }) {
                                        "Check what fits"
                                    }
                                    "."
                                }
                            }
                        }
                    }
                }
            }
            section.band aria-labelledby="h-agents" {
                div.section-head {
                    div {
                        h2 #h-agents { "Use it with an agent" }
                        p {
                            "Agents read a lot and call tools, so use a model with "
                            (term("tool-calling", "tool calling"))
                            " and at least 64K of "
                            (term("context-window", "context"))
                            ", with enough memory for both. Some agent features still use the internet, so don’t "
                            "assume it’s offline."
                        }
                        span.local-agent-links {
                            a.text-link href=(with_task("agents")) {
                                "Find a model for agents "
                                (icon(Icon::ArrowRight, 13))
                            }
                            a.text-link href=(with_task("coding")) {
                                "Find a coding model "
                                (icon(Icon::ArrowRight, 13))
                            }
                        }
                    }
                }
                div.local-recipes {
                    @for g in agent_guides(&agent_tag) {
                        (fold_with(
                            Some(g.id),
                            html! {
                                span.local-recipe-marks aria-hidden="true" {
                                    (local_mark(tool_mark(g.agent.0), g.agent.1, "sm"))
                                    (local_mark(tool_mark(g.runner.0), g.runner.1, "sm"))
                                }
                            },
                            g.title,
                            g.note,
                            html! {
                                p { (g.intro) }
                                (code(&g.command, "command"))
                                a.text-link href=(g.guide) target="_blank" rel="noopener noreferrer" {
                                    (g.guide_words)
                                    " "
                                    (icon(Icon::ExternalLink, 12))
                                }
                            },
                        ))
                    }
                }
            }
        }
    }
}

/// A coding agent run against a model on this computer: the two apps involved, and the commands that connect them.
struct AgentGuide {
    id: &'static str,
    title: &'static str,
    note: &'static str,
    /// The agent, then what runs the model: (logo, name).
    agent: (&'static str, &'static str),
    runner: (&'static str, &'static str),
    intro: &'static str,
    command: String,
    guide: &'static str,
    guide_words: &'static str,
}

/// `tag` names the model each command runs: the visitor's choice when it has one.
fn agent_guides(tag: &dyn Fn(&'static str) -> &'static str) -> [AgentGuide; 5] {
    [
        AgentGuide {
            id: "claude-code-lm-studio",
            title: "Claude Code",
            note: "Through LM Studio",
            agent: ("claude-code", "Claude Code"),
            runner: ("lm-studio", "LM Studio"),
            intro: "Start LM Studio’s server, point Claude Code at it, and pick the loaded model.",
            command: "lms server start --port 1234\n\
                      export \
                ANTHROPIC_BASE_URL=http://localhost:1234\n\
                      export \
                ANTHROPIC_AUTH_TOKEN=lmstudio\n\
                      export \
                CLAUDE_CODE_ATTRIBUTION_HEADER=0\n\
                      claude --model openai/gpt-oss-20b"
                .into(),
            guide: "https://lmstudio.ai/docs/integrations/claude-code",
            guide_words: "LM Studio’s guide",
        },
        AgentGuide {
            id: "claude-code-ollama",
            title: "Claude Code",
            note: "Through Ollama",
            agent: ("claude-code", "Claude Code"),
            runner: ("ollama", "Ollama"),
            intro: "Point Claude Code at Ollama on this computer and name a local model you’ve pulled. Set its context \
                to 64K or more.",
            command: say!(
                "export ANTHROPIC_AUTH_TOKEN=ollama\n\
                 export \
                    ANTHROPIC_API_KEY=\"\"\n\
                 export \
                    ANTHROPIC_BASE_URL=http://localhost:11434\n\
                 claude --model ",
                tag("qwen3.8:27b")
            ),
            guide: "https://docs.ollama.com/integrations/claude-code",
            guide_words: "Ollama’s guide",
        },
        AgentGuide {
            id: "codex-ollama",
            title: "Codex CLI",
            note: "Through Ollama",
            agent: ("codex-cli", "Codex CLI"),
            runner: ("ollama", "Ollama"),
            intro: "--oss tells Codex to use a model on this computer, and --local-provider ollama picks Ollama. Use a \
                model with a 64K+ context window.",
            command: say!("codex --oss --local-provider ollama -m ", tag("gpt-oss:20b")),
            guide: "https://docs.ollama.com/integrations/codex",
            guide_words: "Ollama’s guide",
        },
        AgentGuide {
            id: "openclaw-ollama",
            title: "OpenClaw",
            note: "An always-on personal agent, through Ollama",
            agent: ("openclaw", "OpenClaw"),
            runner: ("ollama", "Ollama"),
            intro: "Ollama installs OpenClaw, runs its setup and starts it. Pick a local model, not one ending in \
                “:cloud”. OpenClaw needs 64K of context or more with local models.",
            command: "OLLAMA_CONTEXT_LENGTH=65536 ollama serve\nollama launch openclaw".into(),
            guide: "https://docs.ollama.com/integrations/openclaw",
            guide_words: "Ollama’s guide",
        },
        AgentGuide {
            id: "hermes-agent-ollama",
            title: "Hermes Agent",
            note: "Through Ollama",
            agent: ("hermes-agent", "Hermes Agent"),
            runner: ("ollama", "Ollama"),
            intro: "Run hermes model, choose Custom endpoint, enter http://localhost:11434/v1, skip the API key and \
                type the model name. Hermes won’t start with less than 64K of context.",
            command: "OLLAMA_CONTEXT_LENGTH=65536 ollama serve\nhermes model".into(),
            guide: "https://hermes-agent.nousresearch.com/docs/integrations/providers",
            guide_words: "Hermes Agent’s guide",
        },
    ]
}

fn bucket(t: &LocalTool) -> &'static str {
    let k = t.kind.to_ascii_lowercase();
    if k.contains("agent") || k.contains("ide") || k.contains("protocol") {
        "agents"
    } else if k.contains("desktop") || k.contains("web ui") {
        "apps"
    } else {
        "engines"
    }
}

pub fn page() -> Page {
    let body = html! {
        div data-tool="setup" data-os-guess { (view(&Setup::read(""))) }
        div.container {
            (fold_with(
                Some("tools"),
                icon(Icon::LayoutList, 20),
                "Apps, engines and agents",
                &say!(LOCAL_TOOLS.len().to_string(), " tools, with versions checked ", date(&DATES.local)),
                html! {
                    div.directory-controls {
                        label.input-box {
                            (icon(Icon::Search, 18))
                            input
                                type="search"
                                data-filter="local-tools"
                                placeholder="Search tools or versions"
                                aria-label="Filter local AI tools";
                        }
                    }
                    div.filter-group.tool-kinds role="group" aria-label="Tool category" {
                        @for (v, label) in [
                            ("all", "All"),
                            ("engines", "Engines & runners"),
                            ("apps", "Desktop & web UI"),
                            ("agents", "Agents & CLIs"),
                        ] {
                            button.chip
                                type="button"
                                data-do="pick"
                                data-pick={ "local-tools=" (v) }
                                aria-pressed=(if v == "all" {"true"} else {"false"}) {
                                (label)
                            }
                        }
                    }
                    div.local-empty data-none="local-tools" hidden {
                        p { "No local tools match that filter." }
                        button.btn type="button" data-do="clear" data-list="local-tools" { "Reset filter" }
                    }
                    div.table-shell {
                        table.data-table.local-table.phone-rows {
                            thead {
                                tr { th { "Tool" } th { "Version" } th { "Kind" } th { "Runs on" } th { "Licence" } }
                            }
                            tbody #local-tools {
                                @for t in LOCAL_TOOLS.iter() {
                                    tr
                                        id={ "tool-" (t.id.0) }
                                        data-find={
                                            (t.name.0)
                                            " "
                                            (t.kind.0)
                                            " "
                                            (t.version.0)
                                            " "
                                            (t.platforms.0)
                                            " "
                                            (t.license.0)
                                            " "
                                            (t.what.0)
                                        }
                                        data-kind=(bucket(t)) {
                                        td {
                                            div.directory-name {
                                                (local_mark(tool_mark(&t.id), &t.name, "sm"))
                                                div {
                                                    a href=(t.url.0) target="_blank" rel="noopener noreferrer" {
                                                        (t.name.0)
                                                    }
                                                    @if t.archived.is_some() { span.pill.pill-amber { "Archived" } }
                                                    small { (t.archived.map_or(t.what.0, |a| a.0)) }
                                                }
                                            }
                                        }
                                        td.mono.local-tool-ver data-label="Version" { (t.version.0) }
                                        td data-label="Kind" { (t.kind.0) }
                                        td data-label="Runs on" { (t.platforms.0) }
                                        td data-label="Licence" { (t.license.0) }
                                    }
                                }
                            }
                        }
                    }
                    p.local-hint {
                        "Commands are examples for a single user on this computer. Check each tool’s own docs before "
                        "changing settings. "
                        (checked_line())
                    }
                },
            ))
        }
    };
    Page {
        path: "/local/setup".into(),
        title: "Set up a local AI model".into(),
        description: "How to run an open AI model on your own computer with Ollama, LM Studio or llama.cpp, test it, \
            then connect Claude Code, Codex, OpenClaw or Hermes Agent."
            .into(),
        section: Section::Local,
        active: "",
        styles: &["controls", "local", "local-setup", "local-tables"],
        terms: &["tool-calling", "context-window"],
        tool: Some("setup"),
        body,
    }
}
