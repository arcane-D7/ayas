# Ayas — Product Requirements Document (PRD)

| | |
|---|---|
| **Status** | Draft v0.1 — para revisão do owner |
| **Data** | 2026-12-27 |
| **Owner** | Marcos Freitas (ArcaneD7) |
| **Repositório alvo** | `arcane-D7/ayas` (a criar) |
| **Licença** | MIT OR Apache-2.0 (crates) — decisão em aberto |
| **Nome** | Ayas — sânscrito *ayas* (अयस्), "ferro/metal" (liga a Rust/ferrum) |

---

## 0. Resumo executivo

Ayas é um **framework full-stack, multi-alvo, escrito em Rust**:

- **Uma linguagem, um projecto, todos os alvos**: web (SSR/streaming/SSG/hydrated WASM), desktop e mobile (render nativo GPU, sem WebView), APIs e jobs.
- **UI com render incremental**: sinais de granularidade fina, DOM patch no browser (sem VDOM), e no nativo um scene graph → display list → `wgpu`/`vello` com dirty-rects, layers e glyph atlas.
- **Estilo utility-first compatível com Tailwind v4**: lê e compila CSS Tailwind (motor Rust: scanner de classes + `lightningcss`), com tokens de design nativos (ex.: Orvalho do Kelor).
- **Backend integrado**: rotas de API por ficheiros, "server functions" tipadas, controllers modulares, extractors, middleware, SSE/WebSocket, cache com tags, jobs.
- **Sistema de build incremental e slim**: cache persistente content-addressed, orçamento de disco imposto (budget), GC, perfis de dev sem debuginfo, e um modo `ayas doctor` que mede o custo em disco de tudo.
- **DX de nível Next.js**: `ayas dev` (watcher + HMR + overlay de erros), `ayas build`, `ayas start`, scaffolding `ayas new`, geração de tipos de rotas.

Slogan de trabalho: **"Next.js ergonomics. Rust performance. Native where it matters."**

KPI de sucesso do MVP:
1. `ayas new` → `ayas dev` → página com 1 ilha interactiva + 1 API route + estilos Tailwind em **< 60 s** (build frio) e **< 1 s** de reload incremental.
2. Target dir de um projecto de exemplo **< 1.5 GB** (vs. típico 3–10 GB), com `ayas doctor` a mostrar o mapeamento.
3. Binário de produção: **< 20 MB** (sem assets); WASM de uma página: **< 100 KB gzip** para uma ilha simples.
4. TTFP (time to first byte) do shell estático **< 50 ms** local; SSR streaming com hole dinâmico a preencher em **< 200 ms**.
5. Zero `unsafe` no código do framework fora dos adaptadores de plataforma (auditável por crate).

---

## 1. Contexto e problema

### 1.1 Estado da arte (pesquisa, Dez 2026)

**Frameworks full-stack Rust (web):**
- **Leptos 0.8.23 (0.9 RC)** — sinais fine-grained (sem VDOM), `view!` macro, SSR + hydration + streaming + **islands** (só o que é `#[island]` vai a WASM), `#[server]` functions via `server_fn` com codecs plugáveis, integrações Axum/Actix, tooling `cargo-leptos`. É o "Next.js do Rust" para web pura (17–21k ★).
- **Dioxus 0.7.10 (0.8 alpha)** — modelo React-like (`rsx!`, hooks/VDOM + sinais), **multi-alvo** (web WASM, desktop/mobile via WebView, SSR, LiveView, TUI), CLI `dx` com **subsecond hot-patching** (experimental; <1 s), fullstack sobre Axum com server functions, SSE, WebSocket, uploads (~39k ★). Mobile é WebView; render nativo WGPU experimental.
- **Yew 0.2x** — `html!`, Elm-like, maior ecossistema de componentes, Trunk, sem SSR a sério.
- **Sycamore / Perseus / Maud / Askama / MiniJinja** — bolsos de nicho.
- **Astro** (islands) e **SvelteKit/Next.js** (JS) são a referência de DX.

**Next.js 16 (Out 2025; docs 2026):** Cache Components (PPR por defeito no App Router; `use cache`, `revalidateTag`), Turbopack estável com **file-system caching** persistente, rotas tipadas, Server Functions/Actions, streaming SSR, metadata API, route groups. Um framework Rust "à Next.js" tem hoje de oferecer este mínimo.

**Styling:** **Tailwind CSS v4** é um rewrite em Rust — **Oxide** scanner (paralelo) + **LightningCSS** (parse/@import/prefix/minify num só passe), `@theme` em CSS, OKLCH. No crates.io já existem pontes: `tailwind` 0.7 (compilador Tailwind 4 em Rust), `lightningcss`, `tailwind-embed` 0.2, `tailwind-typed` (checagem de classes em build-time).

**Build/armazenamento (o problema):**
- O tamanho do `target/` é a **2ª queixa mais comum** do Rust (State of Rust 2025 survey; 1ª = velocidade de compilação).
- Rust/Cargo têm um programa oficial para reduzir o target dir (goal 2026). Experimento em nightly (Ago 2026): `-Zembed-metadata=no` evita duplicar metadados entre `.rmeta` e `.rlib` — no próprio Cargo: dev+incremental+debuginfo 3151 → 2911 MiB (−7,6 %), dev sem incremental sem debuginfo 1000 → 759 MiB (−24 %), release com debuginfo 807 → 537 MiB (−33 %).
- **Medição própria (VM, rustc 1.95.0, arm64):** mini-app Axum+tokio+serde+serde_json+tower-http:

| Perfil dev | Build frio | `target/` |
|---|---|---|
| default (debug=2, incremental) | 47 s | **271 MB** |
| debug=line-tables-only | 42 s | 219 MB (−19 %) |
| **debug=0 (slim)** | 40 s | **153 MB (−44 %)** |
| rebuild incremental (touch main.rs) | — | **0,7 s** |

- Projecto real (Kelor daemon, workspace Rust na VM): `target/` = **1,4 GB** — deps 767 MB, `incremental/` 416 MB, `build/` 157 MB, binário 26 MB.
- Ferramentas existentes: `sccache` (cache compartilhado), `cargo-hakari` (unificar features), `cargo-sweep` (limpeza), `mold`/`lld`/`rust-lld` (link), `cargo-nextest`, `bacon`, `cargo-watch`, backend **Cranelift** (dev mais rápido, ainda experimental/nightly).

### 1.2 Lacunas (o espaço que Ayas ocupa)

| # | Lacuna | Quem falha hoje |
|---|---|---|
| G1 | Full-stack Rust coerente: routing por ficheiros + SSR/SSG/cache + API + styling + build num só | Leptos (web só), Dioxus (SSR secundário), restantes peças isoladas |
| G2 | **Uma UI, todos os alvos**, com render nativo GPU (sem WebView) em mobile/desktop | Leptos não sai da web; Dioxus mobile = WebView |
| G3 | Estilos utility-first que funcionam tanto no DOM como **no render nativo** | Tailwind só existe para web |
| G4 | Consumo de disco de builds de dev **controlado por desenho** (budget, GC, cache) | Cargo não impõe nada; cada workspace acumula GBs |
| G5 | HMR completo em Rust: CSS, templates, e código (subsecond-class) | Dioxus experimental; Leptos recompila WASM |
| G6 | Integração directa com hardware (GPU, sensores, IME, a11y) com "cola fina" documentada | só framework a medida |
| G7 | Cache de dados/PPR com semântica tipada e observável | Leptos tem Suspense mas não cache components |

---

## 2. Personas e Jobs-To-Be-Done

- **P1 — Indie dev Rust (o owner)**: quer entregar apps reais (daemon + UI) sem JS, sem WebView, sem perder a ergonomia do Next.js; ama performance e detesta builds gordos.
- **P2 — Pequena equipa**: precisa de API tipada, auth, DB, cache e deploy simples (binário único).
- **P3 — Agente de IA (Hermes)**: escreve/corrige componentes e rotas; precisa de feedback rápido e erros estruturados (diagnostics JSON, overlay legível por máquina).
- **P4 — Operador de dispositivos**: Android/iOS/desktop com o mesmo código.

JTBD: "Quando começo uma app nova quero `ayas new`, `ayas dev` e ver a minha ideia viva em minutos, sem pensar em toolchain, bundler, CSS pipeline ou rotas."

---

## 3. Princípios (design pillars)

1. **One model, many targets.** A mesma árvore de componentes compila para DOM (wasm), HTML (SSR/SSG) e GPU nativa (wgpu). Uma única API de UI; o renderer é um trait.
2. **Server-first, progressive enhancement.** HTML por defeito; interacção só onde marcada (`#[island]`). "Se não precisa de WASM, não vai."
3. **Incremental em todo o lado.** Render (dirty rects/nodes), build (cache content-addressed), cache de dados (tags), watcher (debounce, montante de ficheiros).
4. **Budgets > promessas.** Tudo tem orçamento medido em CI: latência, tamanho, memória, disco.
5. **Tipos ponta-a-ponta.** Rotas → params → loaders/actions → responses; server fns tipadas; erro de tipo = erro de build.
6. **Adapters first-class.** As "colas finas" por plataforma vivem em crates próprios, com contrato (`trait Platform`) e documentação de topo, versão e matriz de suporte.
7. **Zero magia escondida.** Conventional over configuration com escape hatches explícitos; tudo o que o build faz é listável (`ayas explain`).
8. **Acesso directo ao hardware.** Handles nativos expostos (`AndroidApp`, `UIWindow`, `Device`, `Surface`), zero-copy; unsafe só nos adaptadores e auditável.
9. **Determinismo.** Builds reprodutíveis; locks; cache chaveado por hash; sem relógio a mandar nas saídas.
10. **Documentação executável.** Todos os exemplos do docs compilam em CI; guias de migração por versão.

---

## 4. Referências e lições

- **Do Next.js / Next 16**: file-system routing com layouts aninhados; streaming SSR; **Cache Components/PPR** (shell estático + holes dinâmicos); `use cache` + `revalidateTag`; Turbopack file-system cache (persistente, content-addressed); typed routes; metadata API; route handlers; server actions.
- **Do Leptos**: fine-grained signals; islands; `server_fn` com codecs; `cargo-leptos` faz o pipeline.
- **Do Dioxus**: `rsx!`; `dx` CLI; **subsecond** hot-patching (alvo aspiracional); fullstack sobre Axum; multi-plataforma honesto.
- **Do Astro**: islands; "0 JS por defeito".
- **Do SvelteKit/Remix**: loaders/actions por rota; flash/redirect em server actions.
- **Do Tailwind v4**: CSS-first (`@theme`), Oxide scanner, LightningCSS; `tailwind` crate 0.7 já existe.
- **Do Cargo**: `-Zembed-metadata=no`, perfis dev, `incremental`, `codegen-units`, `--remap-path-prefix`, sccache.

---

## 5. Arquitectura

### 5.1 Workspace de crates

```
ayas/                              # repo umbrella
├── crates/
│   ├── ayas/                     # facade + prelude (re-exports)
│   ├── ayas-elements/            # schema HTML + ARIA (gerado)
│   ├── ayas-reactive/            # signals, scopes, memos
│   ├── ayas-core/                # IR Node, erros, tipos comuns, a11y
│   ├── ayas-macros/              # rsx!, #[server], #[island], #[cache], route!
│   ├── ayas-router/              # scanner file-based, path params tipados, precedence
│   ├── ayas-render-ssr/          # HTML streaming renderer (holes/Suspense)
│   ├── ayas-render-dom/          # patcher DOM + hydration (wasm32)
│   ├── ayas-scene/               # native: estilo → taffy → display list → diff
│   ├── ayas-gpu/                 # backend wgpu/vello (atlas, layers, scheduler)
│   ├── ayas-style/               # utility engine, @theme, tokens, lightningcss
│   ├── ayas-server/              # hyper/axum: SSR, api routes, server fns, SSE/WS, middleware
│   ├── ayas-cache/               # CAS de build (BLAKE3) + manifestos; data cache em runtime
│   ├── ayas-assets/              # assets: hashing, manifest, embeds, compression
│   ├── ayas-build/               # orquestrador de build, cache persistente, budgets
│   ├── ayas-dev/                 # watcher, HMR, error overlay
│   ├── ayas-cli/                 # binário `ayas`
│   ├── ayas-platform/            # trait Platform + capacidades (input, ime, a11y, fs…)
│   ├── ayas-desktop/             # winit + wgpu (Win/Linux/macOS)
│   ├── ayas-android/             # android-activity + ndk + jni
│   ├── ayas-ios/                 # winit/objc2
│   └── ayas-test-support/        # harness de testes, golden snapshots
├── examples/{hello,blog,islands,desktop-notes,android-demo}/
└── docs/{PRD.md,architecture-review-01.md,decisions.md,dev-charter.md}
```

> Grafo refinado (v1.1, com camadas e lei de dependências):
> `docs/architecture-review-01.md` §4.1–4.2. Nota: `ayas-scene`/`ayas-gpu` dividem o
> antigo `ayas-render-gpu`; `ayas-elements` e `ayas-reactive` nasceram na revisão.

### 5.2 Camadas lógicas

```
┌──────────────────────────── ayas (facade) ─────────────────────────────┐
│  app.rs (routes tree)  |  components (*.rs)  |  *.css (tailwind/theme) │
├────────────────────────────────────────────────────────────────────────┤
│ ayas-core: Signal/Resource/View<Target> · Error · RequestCtx            │
├──────────────┬───────────────────────────────┬────────────────────────┤
│ router+macros│  renderers                     │  server                │
│  (file tree) │  ssr → html stream            │  axum/hyper            │
│              │  dom → wasm patch             │  api routes            │
│              │  gpu → wgpu native            │  server fns (RPC)      │
├──────────────┴───────────────────────────────┴────────────────────────┤
│ cache · assets · style · telemetry                                     │
├────────────────────────────────────────────────────────────────────────┤
│ platform adapters: web-browser | desktop | android | ios | edge-wasm   │
└────────────────────────────────────────────────────────────────────────┘
```

### 5.3 O modelo de UI (uma árvore, três renderers)

```rust
// components (compilam para ssr, dom e gpu)
#[island]
fn Counter() -> Node {
    let (count, set_count) = signal(0);
    rsx! {
        <button onclick={move |_| set_count.update(|n| *n += 1)} class="px-4 py-2 rounded-xl bg-primary">
            "Clicks: " {move || count.get()}
        </button>
    }
}
```

- `rsx!` (JSX-like, espelho da API HTML — D-02) devolve uma **IR concreta `Node`** consumida
  pelos 3 renderers (HTML stream, DOM patch wasm, cena GPU) — sem trait genérico por renderer.
- **Reactividade**: signals `Copy` (modelo Leptos) com `Dyn` children; sem VDOM — cada `move ||` é um nó que se actualiza sozinho.
- **SSR**: escreve HTML em streaming; ilhas emitem marcadores de hidratação, props serializadas com escape (`<`, `</script`).
- **DOM**: hydrate sem re-render; patch por nó (ids determinísticos por slot — review §4.5).
- **GPU nativa**: a mesma árvore mapeia para nós de layout (taffy), estilo (tokens/CSS-like), e a display list do `ayas-scene`/`ayas-gpu` (dirty rects, layers, glyph atlas).
- **Diferenças entre alvos** ficam em `ayas-platform` (capabilities): `pointer` vs `touch`, `hover`, inset safe-area, back-gesture, IME, a11y.

### 5.4 Pipeline de build (dev e prod)

```
source (rs + css + assets)
   │  ayas-build: grafo de tarefas (DAG) content-addressed
   ├─ rustc server (host)        ──► binário único (assets embed embutidos)
   ├─ rustc wasm32 client        ──► .wasm (wasm-bindgen) + wasm-opt
   ├─ ayas-style: tailwind scan  ──► CSS (lightningcss) + critical CSS
   └─ assets: hash + manifest
   ▼
cache: ~/.ayas/cache/<hash> (CAS, hardlinks, GC por LRU)
project target: <repo>/.ayas/target (ephemeral, budgeted)
```

---

## 6. Requisitos funcionais (FR) — sumário executável

### Routing (file-based)
- **FR-R1** `app/` com ficheiros: `page.rs`, `layout.rs`, `loading.rs`, `error.rs`, `not_found.rs`, `route.rs` (handler API), `middleware.rs`.
- **FR-R2** Segmentos dinâmicos `[id]`, catch-all `[...slug]`, grupos `(marketing)` sem segmento, `@slot` catch-up.
- **FR-R3** Precedência determinística: estático > dinâmico > catch-all; conflito = erro de build com caminho e linha.
- **FR-R4** Rotas tipadas: `#[ayas::route]` gera `Routes::blog_post(id: &str) -> Url`; `ayas generate routes` (opcional).
- **FR-R5** Layouts aninhados com herança de providers (tema, locale, auth) e error/loading boundaries por nível.
- **FR-R6** `not_found` e `error` default + catch (error em SSR deixa de vazar panics; sempre 500 com referencia de erro).

### Rendering & caching
- **FR-V1** Modos por rota: `Static` (build-time), `Server` (SSR streaming), `Spa`/`Client`, `Isr { revalidate }`, `Ppr` (shell estático + holes).
- **FR-V2** `#[island]` → só esse componente vai a WASM (bundle por ilha); SSR do resto.
- **FR-V3** Cache Components: `#[cache]`/`use cache` em funções/componentes: a chave inclui argumentos + `cache-key`; scope global; `revalidate_tag("tag")`; TTL vs stale-while-revalidate.
- **FR-V4** PPR: shell gerado em build; holes dinâmicos streamed no request; fallback `<Suspense>`.
- **FR-V5** Cache tem que ser observável: `ayas inspect cache`, headers `x-ayas-cache: HIT|MISS|STALE`, métricas.
- **FR-V6** Metadata: `#[page(meta(...))]` / API por rota; `<title>`, `<meta>`, OpenGraph, canonical; decide-se antes do streaming (crawlers).

### Server functions & API routes
- **FR-S1** `#[server]` fn async → endpoint POST (default) com codec (JSON/bincode/postcard) e path estável `/__ayas/fn/<hash>`; o build client substitui o corpo por chamada HTTP tipada.
- **FR-S2** API routes: `app/api/users/route.rs` com `pub async fn GET(ctx) -> Result<Json<…>>`; export `POST PUT PATCH DELETE OPTIONS HEAD`.
- **FR-S3** Controllers modulares: `#[controller("/v1/users")] impl Users { #[get("/")] fn list… }` com extractors (`Path`, `Query<T>`, `Json<T>`, `Session`, `State<T>`).
- **FR-S4** Middleware: `fn middleware(ctx, next)` em `middleware.rs` ou global (`ayas.toml`); ordem documentada (onion model); composable tower layers via adapter.
- **FR-S5** Streaming: SSE e WebSocket de primeira classe com helpers `Sse::new(stream)`, `WsUpgrade`.
- **FR-S6** OpenAPI gerado dos tipos de route/controller + Swagger UI opcional.

### Styling
- **FR-C1** Utility-first: classes Tailwind v4 compiladas pelo engine `ayas-style` (motor Rust: scanner + `@theme` + `lightningcss`), ou `tailwind` crate 0.7 como backend alternativo.
- **FR-C2** `ayas-style` aceita **CSS Tailwind v4 existente** (tokens `@theme`, `@utility`, variantes `dark:`, `focus:`); gera uma folha de estilos ou (alvo nativo) um mapa de estilos struct.
- **FR-C3** Tokens de design: `theme.css` → `Theme` tipado (`var(--color-primary)`), com fallback para o tema Orvalho.
- **FR-C4** Classes são validáveis em build-time: classe desconhecida → aviso; `--strict-classes` → erro.
- **FR-C5** Purge/scanner determinístico (rápido; hash de conteúdo; cache incremental).
- **FR-C6** No render nativo: subconjunto suportado documentado (flex/grid via taffy; cores; radius; spacing; tipografia; sombras SDF; variantes de estado/media).

### Dev server
- **FR-D1** `ayas dev`: watcher (debounce configurável) + rebuild incremental; porto fixo; erros em overlay HTML + terminal (diagnostics do rustc via `--message-format=json`).
- **FR-D2** HMR em 3 níveis: CSS (hot swap < 50 ms), templates/views (re-build da ilha; no nativo reload de view), código Rust server (restart com estado preservado: DB pool, sessões em memória via hot-state, quando possível); código nativo (hot reload opcional via subsecond-class, atrás de flag).
- **FR-D3** Estado: preservar estado de sinais no cliente no HMR; re-executar só o componente sujo.
- **FR-D4** Overscroll/… não; `ayas dev --open` etc.

### Build system
- **FR-B1** `ayas build` → grafo de tarefas com cache persistente (content-addressed); outputs com hash; relatório `ayas build --report json`.
- **FR-B2** Perfis: `dev` (fast, debug=0), `ci` (incremental off), `release` (lto, strip, opt-level=3, panic=abort para wasm).
- **FR-B3** **Budget de disco**: `ayas doctor` mostra top ofenders (deps, incremental, build, cache); `ayas clean` com política; aviso/erro acima do budget do projecto (ex.: 2 GB default, override).
- **FR-B4** Cache externo: sccache-compatível ou store própria em `~/.ayas/cache`; GC LRU com quota global (default 10 GB).
- **FR-B5** Build determinístico e reprodutível (`--remap-path-prefix`, sem timestamps em assets).
- **FR-B6** Cross-compile: `ayas build --target android|ios|linux|macos|windows|web`; delega ao adaptador.
- **FR-B7** "Slim build": qualquer build de dev nunca gera DWARF completo por defeito; `ayas doctor --why <crate>` explica.

### CLI
- **FR-CLI**: `ayas new <name> [--template]`, `ayas dev [--port] [--host]`, `ayas build [--release] [--target]`, `ayas start`, `ayas generate route|controller|component|page`, `ayas doctor`, `ayas clean [--older-than]`, `ayas inspect`, `ayas explain`.

### Plataformas/hardware
- **FR-P1** Web: browser (WASM + DOM) e edge (wasm32-wasip1) para SSR edge opcional.
- **FR-P2** Desktop: winit+wgpu (Windows/macOS/Linux), menu, atalhos, abertura de URL.
- **FR-P3** Android/iOS: native activity, safe-area, back gesture, IME, a11y (accesskit), permissões.
- **FR-P4** Acesso directo: `platform_handle!()` que devolve o handle nativo; APIs de hardware (camera, sensores, vibração) via `ayas-platform` com fallbacks documentados.

---

## 7. Subsistemas — detalhe técnico

### 7.1 Router

- Scanner de `app/`: ordena e constrói tree; valida DAG de layouts; associa `loading`, `error`, `not_found` ao segmento.
- Matching: prioridade por (estático > dinâmico > catch-all) e por número de segmentos; trailing slash = 308 redirect configurável.
- Query e params: tipos `Params<T>`/`Query<T>` derivados com `serde`.
- `middleware.rs` corre por nível do layout (ex.: auth no grupo `(app)`).
- Geração opcional de `routes().blog_post(id)` para links type-safe.
- **Armadilhas**: path traversal com percent-encoding (`%2e%2e`), separadores Windows, rotas com caracteres não-ASCII (normalizar NFC), colisão case-insensitive em macOS, colisões de catch-all com estáticos.

### 7.2 Render modes (por rota)

| Modo | Quando | Pipeline |
|---|---|---|
| `Static` | build-time | render HTML em build; servido do manifest |
| `Server` | default | SSR streaming; `<Suspense>`/`<Resource>` |
| `Isr{revalidate}` | conteúdo mutável | static revalidado background |
| `Ppr` | shell + dinâmico | shell estático; holes preenchidos a correr |
| `Client` | SPA | o server manda shell vazio + wasm |

Regras duras:
- Se um componente `Static`/`Ppr`-shell lê `cookies`/`headers`/tempo → **erro de build** (não pode ser estático).
- `#[island]` não pode ser children de uma parte estática sem passar props serializáveis (erro de build com sugestão).
- Stream: o servidor escreve o shell imediatamente; holes em `<template data-haya>` com `shadowroot`-free (`<script>` inline mínimo). Backpressure via `http_body::Body` (poll_frame).

### 7.3 Server functions

- Macro `#[server]` analisa a fn: gera (a) endpoint no router do server; (b) stub client.
- **Contrato**: POST JSON por omissão; métodos configuráveis; `codec = "json" | "postcard" | "bincode"`.
- **Segurança**: CSRF via `Origin`/`Sec-Fetch-Site` obrigatório por omissão; cookies `SameSite=Lax`; `#[server(auth = "session")]` injecta `Session`; limite de body (default 1 MB; override).
- **Serialização**: `Accept` version; header `x-ayas-version` do build do cliente; incompatível = 400 estruturado (rolling deploy).
- **Erros**: `Result<T, ServerError>` com `code` estável; erros internos nunca vazam detalhes em prod.
- **Streaming de resposta**: `#[server(stream)]` → SSE; upload via multipart streaming.
- **Batching**: chamadas no mesmo tick agregadas num só POST (opcional; como `@tanstack`); activar só se medido.

### 7.4 Cache & revalidação (Ayas Cache Components)

- Camadas: (1) *request memo* por request (dedupe); (2) *data cache* global (in-memory LRU; adaptador para redis/postgres); (3) *full route cache* (SSG/ISR/PPR shell).
- API: `#[cache(key = "...", ttl = "1h", tags = ["posts"])]` em funções; `revalidate_tag("posts")`; `revalidate_path("/blog")`.
- Semântica: `stale-while-revalidate` por defeito para ISR; `cache-hit` headers; `Vary` explícito (cookies/auth nunca cacheados por omissão).
- **Multi-instância**: invalidação por tags via pub/sub (redis) com fallback de TTL; versões monotónicas por tag para detectar staleness.
- **Race / edge cases**: stampede (single-flight por chave), cache poisoning (chave inclui tenant/user quando aplicável), relógio (TTL por `Instant` no processo; cross-instance via timestamp + skew tolerance), cache de erro (não cachear 5xx).
- Observabilidade: `ayas inspect cache` lista chaves/tags/TTL; métricas hit/miss.

### 7.5 Styling (engine)

- `ayas-style`:
  1. **Scanner** de classes em `.rs`/`.css` (token-aware: ignora comentários, strings não-classe; detecta strings em `class=`; suporte a `ayas-style!` macro que escapa classes dinâmicas).
  2. **Theme**: `@theme { --color-primary: … }` → tokens; fallback Orvalho embutido.
  3. **Gerador**: classes Tailwind v4 → CSS (via `lightningcss` para parse/minify/prefix); ou delegar ao `tailwind` crate; aplicar `@apply`/`@utility`.
  4. **Output**: `style.css` com hash + critical CSS por rota (extraído do render) + preload.
  5. **Native**: o mesmo mapa de classes → `Style` struct (padding/margin/cor/radius/fonte/layout) para o renderer GPU; classes não suportadas no native = aviso de build (lista em docs).
- Variantes: `hover:`, `focus:`, `active:`, `disabled:`, `dark:` (tema Orvalho), `sm:/md:/lg:` (breakpoints via taffy constraints), `group-*` (parent state).
- **Edge cases**: classes concatenadas dinamicamente (não detectadas) → usar `ayas-style!` ou safelist; conflito de utilities (ordem determinística por camadas); `!important`; variantes de a11y (`aria-selected`); animações → keyframes CSS (web) / timeline nativa (GPU); unidades (rem base 16, DPR).
- Determinismo: o CSS é função pura do conjunto de classes + tema; hash estável.

### 7.6 Assets

- `assets/` → hash (FNV/xxh3/SHA256 trunc), manifest JSON gerado; `asset!("/logo.png")` resolves em compile-time para URL+href.
- Imagens: pipeline opcional (resize/avif/webp com crate `image`/`ravif`); `LazyImage` com placeholder LQIP.
- Embutir em binário: `include_dir`-style com compressão (brotli/zstd), servido com ETag imutável.
- **Edge cases**: cache busting em HTML (não cachear HTML), deslocamento de layout (dimensões obrigatórias em `img`), fonts (subset/w3c-woff2), MIME sniffing, range requests.

### 7.7 Dev server & HMR

1. `ayas dev` sobe: watcher (notify crate; debounce 30–100 ms) + orquestrador de build + servidor HTTP (SSR + HMR WS endpoint) + overlay.
2. Mapa de invalidação: ficheiro → crate → alvo (server/wasm/css) → acção (restart/hot-swap).
3. **CSS**: re-scan incremental → novo `style.css` → push via WS → `<link>` swap (sem reload).
4. **View/`island`**: rebuild do crate wasm (incremental) → push módulo (`import(url+hash)`); estado preservado re-executando os handlers nos nós existentes.
5. **Server code**: rebuild binário (incremental) → **restart do servidor com hot-state** (re-liga TCP sockets; DB pools recriadas; sessions em `HotState` preservadas) → browsers re-ligam ao WS.
6. **Erros**: rustc JSON diagnostics → overlay com ficheiro/linha (clicáveis) + snippet; erro de SSR → página de erro preservando stack (dev only).
7. **Nativo**: rebuild do binário; `subsecond`-class hot-patching atrás de flag (experimental); fallback: restart (app state em ficheiro de sessão dev).

**Edge cases**: tempestade de saves (atomic rename) → debounce + coalescing; `.gitignore`-like ignore (target/.ayas/…); ficheiro em falta (deletar rota) → rota desaparece sem restart total; porto em uso → mensagem clara + `--port`; Linux inotify watch limit; macOS FSEvents; Windows ReadDirectoryChangesW (paths longos).

### 7.8 Build system (slim, incremental)

**Orquestração**: grafo de tarefas (nodes: rustc-server, rustc-wasm, style, assets, link/copy) com fingerprints (inputs hash + env + flags + toolchain version). Cache em `~/.ayas/cache` (CAS) e `target` do workspace.

**Perfis** (defaults propostos, medidos em §8):

```toml
# Ayas gera isto automaticamente se o projecto não tiver [profile.*]
[profile.dev]
debug = 0            # sem DWARF; line-tables só com --debug-info
incremental = true
codegen-units = 256

[profile.ci]
inherits = "dev"
incremental = false
debug = 0

[profile.wasm-dev]
inherits = "dev"
opt-level = 0

[profile.release]
lto = "thin"
codegen-units = 1
strip = "symbols"
panic = "abort"
opt-level = 3
```

- **Disk budgets**: `.ayas/target` ephemeral (default cap 1.5 GB per project; warn 1 GB) + `~/.ayas/cache` global (default 10 GB, LRU).
- **`ayas doctor`**: tabela por directório (deps/incremental/build/bin) + top 20 crates por tamanho + sugestões (ex.: `debug=0` já activo; `-Zembed-metadata=no` em nightly; remover `target`).
- **`ayas clean`**: `--all`, `--older-than 7d`, `--cache`.
- **Linker**: preferir `mold` → `lld` (rust-lld) → GNU ld; autodetect.
- **`cargo-hakari`-like**: consolidar features duplicadas no workspace para reduzir rebuilds e bloat (opcional, `ayas build --unify-features`).
- **Cache remoto** (opcional): sccache/GHA cache ponta a ponta; fingerprints incluem `--remap-path-prefix` para portabilidade.
- **Reprodutibilidade**: `SOURCE_DATE_EPOCH`; ordenação estável de manifest; sem `SystemTime::now()` embutido.

### 7.9 Plataformas e hardware

| Alvo | Renderer | Janela/loop | Cola fina (crate) |
|---|---|---|---|
| Web browser | DOM (wasm) + hydration | browser | `ayas-render-dom` |
| Desktop | wgpu (Vulkan/Metal/D3D12/GL) | winit | `ayas-desktop` |
| Android | wgpu (Vulkan) | android-activity | `ayas-android` (ndk/jni) |
| iOS | wgpu (Metal) | winit/objc2 | `ayas-ios` |
| Edge wasm | SSR wasm32-wasip1 | — | `ayas-adapter-edge` |

- Interface `Platform`: `window()`, `input()`, `ime()`, `clipboard()`, `haptics()`, `a11y()`, `fs()`, `notify()`; capacidades (`capabilities()`) usadas por `#[cfg(feature)]`-like.
- **Escape hatch**: `ayas_platform::raw()` devolve handles nativos (ex.: `AndroidApp`, `UIWindow`, `wgpu::Device`); documentado por plataforma com exemplo.
- **A11y**: `accesskit` (desktop/android 0.10/ios 0.3) — obrigatório no MVP nativo para o caminho "app real".
- **IME/text input**: Android `InputConnection` (JNI); iOS `UITextInput` (objc2); desktop via winit IME.
- **iOS build**: só em macOS (Xcode) — documentado como limitação de CI.

### 7.10 Observabilidade

- Build: timings por tarefa, JSON report, `ayas doctor`, `--trace`.
- Server: `tracing` + `tower-http::TraceLayer`; correlação de request; `Server-Timing` header dev.
- UI: contadores de frames, dirty-rect area, glyph cache hit rate (dev overlay opcional).

---

## 8. O problema do armazenamento (deep dive)

### 8.1 Onde vai o disco (medido)

Projecto real (Kelor, 1,4 GB): `deps/` 767 MB (todas as crates dependentes compiladas com debuginfo+incremental), `incremental/` 416 MB (artefactos de compilação incremental), `build/` 157 MB (output de build scripts), binários 26 MB.
Mini-app Axum (271 MB default; deps ≥90 %).

Factores: (a) debuginfo DWARF é enorme; (b) compilação incremental guarda estado por crate/unidade; (c) metadata duplicada `.rmeta` ↔ `.rlib`; (d) cada dependência compilada por perfil/alvo; (e) builds semi-frios por falta de perfil unificado; (f) artefactos de teste; (g) `target/` de várias branches no mesmo checkout.

### 8.2 Alavancas e ganhos esperados

| Alavanca | Efeito | Custo |
|---|---|---|
| `debug = 0` no dev (perfil Ayas) | **−44 %** (medido: 271→153 MB) | sem source-level debug (ok em dev; usar `line-tables-only` quando precisar de backtraces) |
| `debug = "line-tables-only"` | −19 % (medido: 219 MB) | só linhas em backtraces |
| `-Zembed-metadata=no` (nightly) | −5 a −33 % (Rust blog 2026) | nightly; experimental |
| `incremental = false` para CI | −30 a −50 % do `incremental/` | CI recompila mais |
| `sccache` / cache CAS partilhada | evita recompilar deps entre workspaces | dependências externas; manutenção |
| `cargo-hakari` (workspace-hack) | menos duplicação de features → menos compilação | ficheiro gerado extra |
| `ayas clean --older-than` / GC LRU | limita à quota | política a definir |
| dividir workspace em crates estáveis | rebuilds menores, artefactos reutilizáveis | disciplina |
| `strip = "symbols"` (release) | binários −60–80 % | — |

### 8.3 Desenho Ayas para disco

1. **Perfil dev Ayas**: `debug = 0`, `incremental = true`, `codegen-units = 256`, `opt-level = 0`. Override por env `AYAS_DEBUGINFO=line-tables|full`.
2. **`.ayas/target` por projecto** com **budget**: warn 1 GB, cap 1.5 GB (configurável); ao exceder: `ayas doctor` sugere e `ayas dev` avisa (não bloqueia).
3. **Cache global** `~/.ayas/cache` (CAS por hash de artefactos; hardlinks para o projecto) com GC LRU (default 10 GB). Vantagem: dois projectos com os mesmos deps não duplicam 2×.
4. **`ayas doctor`** — tabela por pasta, top crates, e "porquê" (`ayas explain --crate proc-macro2`).
5. **`ayas clean`** com políticas e segurança (nunca apaga `~/.ayas/cache` sem `--cache`).
6. **Slim WASM**: `wasm-opt -Oz`, `panic=abort`, `lto=true`; cache de wasm-bindgen por versão (evitar mismatch de versões de wasm-bindgen → erro conhecido de builds).
7. **Unificação de features** (`ayas build --unify-features`) e **workspace-hack** gerados.
8. **Linker rápido** (mold/lld) e `rust-lld` no cross.
9. **CI**: `ayas build --profile ci` (incremental off) + sccache opcional; cache de `.ayas/cache` entre jobs.

### 8.4 Critérios de aceitação

- Projecto template `ayas new blog` → `ayas dev` frio: target ≤ 1.0 GB; quente (editar view): ≤ 2 s; `ayas build --release`: target ≤ 0.8 GB.
- `ayas doctor` mostra ≥ 90 % do espaço em **categorias nomeadas**.
- Budget enforcement: escrever 2 GB é impossível sem `AYAS_NO_BUDGET=1` (o build falha com instrução).

---

## 9. Catálogo de edge cases & problemas (a tratar no desenho)

### 9.1 Router
- Precedência de estáticos vs dinâmicos vs catch-all; conflitos → erro de build.
- URL-encoded `%2e%2e`, double slashes, `?query` vazia, `+` vs `%20` (form vs path).
- Unicode NFK vs NFC em paths (macOS); case-insensitivity (macOS/Windows FS).
- Trailing slash (308) e `index`; `.well-known` + `robots.txt` (servidos antes do router).
- HEAD/OPTIONS e CORS preflight; métodos não permitidos → 405 com `Allow`.
- Route groups sem segmento; layouts partilhados; 404 aninhada.
- Rotas que colidem com ficheiros de `public/`.
- Params tipados: `i64` inválido → 400 (não 500); catch-all vazio (`/a` vs `/a/`).
- i18n prefix (`/[lang]`) e detecção de locale (Accept-Language) — via middleware, não mágico.
- Rewrites/redirects em config: loops → detectar (limite 5) e erro de build.

### 9.2 SSR / streaming / hydration
- Hydration mismatch (server vs client): em dev → erro fatal com diff; em prod → recuperar + log.
- Escaping de props serializadas (`<`, `</script`, `<!--`, U+2028/2029) — o vetor clássico de XSS em SSR.
- Streaming: cliente lento → backpressure; cliente fecha → abortar tasks (drop guard); timeout por request.
- Ordens de Suspense fora-de-ordem: script de hidratação tem de os resolver sem bloquear.
- `<Suspense>` dentro de `<table>`/`<select>` (HTML inválido) — documentar / desactivar.
- Cookies/`headers()` lidos em shell estático → erro de build (classificar `dynamic` automaticamente).
- Metadata/`<title>` depois do flush → usar `metadata` separada; crawlers não correm JS.
- 103 Early Hints; HTTP/1.1 chunked vs HTTP/2; compressão streaming (zstd).
- Set-Cookie múltiplos; Vary: Accept-Encoding; ETag e cache proxies.
- Panic no render → 500 (dev: stack; prod: id de erro).
- SSR de componentes com estado aleatório/time → build deve falhar em `Static`.
- `<form>` sem JS: server actions precisam de fallback para POST normal (progressive enhancement).

### 9.3 Server functions / API
- CSRF: validar `Origin`/`Sec-Fetch-Site`; SameSite; duplo-submit token opcional.
- Autenticação: sessão vs bearer; scopes; 401 vs 403; nunca confiar em headers do cliente (`X-Forwarded-*`) salvo atrás de proxy confiável.
- Payload grande/abortado → limites de body e streaming de multipart.
- Serialização: mismatch de versão cliente/servidor (rolling deploy); enums serde (tag/untagged); NaN em JSON.
- Timeouts (request, body, idle keep-alive); graceful shutdown (drain connections, SSE notificados).
- Cancelamento: drop do future do handler → rollback de transacção (RAII guard).
- Rate limiting e bruting; blowfish? — via middleware.
- SSE/WS atrás de proxies (buffering), heartbeats, reconexão com Last-Event-ID (SSE) e backoff.
- OpenAPI drift: gerar e testar contratos em CI.
- Blocking: operações CPU/sync em `spawn_blocking`; pool starvation (SQLx pool size vs cpu).
- SQLite: WAL, single-writer; NFS locks (evitar).
- Erros tipados: `thiserror` + códigos estáveis; não vazar `sea_orm` errors.
- `Content-Type` checking; charset (UTF-8); JSON bom? BOM rejeitado.
- Cookie parsing: duplicados; `__Host-` prefix; Path/Domain; Secure.

### 9.4 Build / HMR / disco
- Fingerprint invalidation errada (cargo incremental vs cache própria) → build velho servido; mitigação: versionar schema de cache e incluir rustc/cargo/ayas em hash.
- `target/` partilhado entre processos (cargo locks): `ayas dev` = processo de build único por workspace.
- Alvos wasm vs host no mesmo workspace: feature unification (resolver v2 vs v3) — mutar features por target pode reaparecer.
- Caminho com espaços/acentos/emojis (Windows/macOS) — funções do FS com Path (não str).
- Windows `MAX_PATH` e locks de ficheiros (processo a correr segura o binário) — copiar antes de executar.
- Watch storms (saves atómicos de editores); ficheiros gerados pelo build em directórios vigiados (loop) → ignorar `.ayas/`.
- inotify limits (fs.inotify.max_user_watches) → mensagem clara.
- Rebuild loop por `ayas.toml` gerado; lockfile.
- Determinismo: `SOURCE_DATE_EPOCH`, `--remap-path-prefix`, evita `target` paths no binário.
- `wasm-bindgen` versão (cli vs crate) mismatch → erro de build claro com versões.
- `wasm32-unknown-unknown` sem std features (temp, time) — polyfills / documentar (`js-sys`).
- Linker OOM em ARM pequeno; paralelismo e jobs (RAM~linker).
- Cache corrompida (crash no meio) → verify hash; atomic write (tmp+rename).
- CI sem cache (compila 5–15 min) — template com cache; ou usar sccache.

### 9.5 Styling
- Classes dinâmicas (`format!("text-{}", color)`) não detectadas → `ayas-style!` ou safelist.
- `@apply` em CSS do utilizador; ordem/cascade; especificidade; `!important`.
- Variantes aninhadas/arbitrárias (`[&>*]:p-2`), com vírgula interpretada (escape).
- Valores arbitrários (`w-[calc(100%-1rem)]`) — parsing; CSS escape.
- Fontes (woff2 subset), `font-display: swap` (CLS), unidades rlx/vw.
- Dark mode: `dark:` por classe vs `prefers-color-scheme`; tokens Orvalho; flash de tema (script inline).
- Geração de CSS crítico e inconsistência com HMR.
- Native: classes não suportadas (aviso), pseudo-classes, `position: absolute` e scroll container (taffy não faz scroll — camada própria), animações (timeline própria), text-shadow vs SDF.
- RTL: `ms-`/`me-` lógicos; `dir=rtl`.
- Print/`@media print` → web sim, native ignorar.

### 9.6 Nativo (GPU / plataforma)
- Perda de device/surface (Android rotação, background) — recriar pipelines e atlas.
- Ciclo de vida suspend/resume; guardar estado.
- IME (composição, selecção, teclado virtual a cobrir o input, `adjustResize`).
- Densidade/DPI, safe-area, notch.
- A11y (focus order, anúncios, nós semânticos).
- Gesture back (Android preditivo); atalhos de teclado desktop.
- Memória GPU (texturas grandes); atlas eviction; OOM em iOS.
- Frame pacing: 60/90/120 Hz; jank; animações suspensas em background.
- Fontes do sistema vs embutidas; fallback por glifo (CJK, emoji).
- Texto bidi (árabe/hebraico) e shaping complexo (Devanagari) → parley.
- Teclado físico + soft; composição; autofill.
- Permissões runtime (notificação, localização, camera) e callbacks.
- Multi-window/split-screen; orientação; foldables (tamanho dinâmico).
- Correcção de cor (HDR) — v1 ignorar.

### 9.7 Segurança
- XSS via SSR (escaping por defeito, `raw_html!` explícito).
- CSRF (server fns), SSRF (fetch no servidor — allowlist/deny private ranges), open redirect.
- Path traversal em static e assets (`..`, symlinks).
- Deserialização: limits, `#[non_exhaustive]`, rejeitar campos desconhecidos? (config).
- CSP gerada (nonce para scripts inline de hidratação); `X-Frame-Options`/frame-ancestors.
- Secrets: nunca embutir no wasm/hydration; `env!` só no server; erro de build se `#[server]` expõe tipo cliente.
- Rate limit; abuse de cache (chaves com input do utilizador, cache poisoning).
- Supply chain: `cargo-deny` (licenças, advisories), `cargo audit`, SBOM.

---

## 10. Non-goals (v1)

- Renderização web por WebView no nativo (rejeitado de propósito).
- JS como linguagem de primeira classe (só interop pontual em wasm-bindgen).
- RSC/Server Components com dupla semântica JS — substituído por `#[island]` + `#[server]`.
- Hot-patching de código nativo em produção.
- Multi-tenant SaaS platform (é framework, não hosting).
- Suporte iOS em CI Linux.
- CMS, admin UI, auth provider completo (só primitivas + receitas).

---

## 11. Performance budgets (NFR)

| Métrica | Alvo MVP | Alvo 1.0 |
|---|---|---|
| Cold build (`ayas new` template, CI) | ≤ 90 s | ≤ 45 s |
| Incremental rebuild (1 view) | ≤ 3 s | ≤ 1 s |
| CSS HMR round-trip | ≤ 100 ms | ≤ 50 ms |
| Server binary (release, sem assets) | ≤ 20 MB | ≤ 12 MB |
| WASM ilha simples (gzip) | ≤ 120 KB | ≤ 60 KB |
| Target dev (template) | ≤ 1.5 GB | ≤ 800 MB |
| SSR p50 latência local | ≤ 15 ms | ≤ 5 ms |
| TTFP shell estático | ≤ 50 ms | ≤ 30 ms |
| Fingerprint browser | ≤ 25 ms | ≤ 15 ms |
| Memória RSS servidor idle | ≤ 25 MB | ≤ 15 MB |

Gate: benchmarks em CI (critério de merge); `ayas doctor` mostra os números.

---

## 12. Roadmap e escopo do MVP

| Fase | Entrega | Critério de saída |
|---|---|---|
| **M0 — Spike (1–2 sem)** | `ayas-router` mínimo + `rsx!` + SSR string + `ayas-style` (Tailwind subset) + `ayas-server` (axum) + 1 template `hello` | `ayas new hello && ayas dev` serve HTML estilizado |
| **M1 — Core** | File routing completo; `#[island]` + hydration wasm; `#[server]`; SSG; cache request; assets manifest; `ayas build` | Template blog com 3 páginas (static+islands+server fn) |
| **M2 — Fullstack** | API routes/controllers + extractors; middleware; SSE/WS; Cache Components (PPR/ISR); revalidate; OpenAPI | Todo API com CRUD, cache e SSE |
| **M3 — Build slim & DX** | `ayas doctor`, budget, GC, cache CAS; perfil dev slim; overlay de erros; HMR CSS/view/server | Target ≤ 1.5 GB template; HMR < 1 s; doctor |
| **M4 — Nativo** | `ayas-scene` + `ayas-gpu` (vello/wgpu) + `ayas-desktop` + app exemplar; a11y desde o MVP | App nativa de notas no Linux; mesma `rsx!` |
| **M5 — Mobile** | `ayas-android` (redroid15 no CI), depois `ayas-ios` | Demo apk com UI nativa |
| **M6 — 1.0** | estale API freeze; docs; migração; benchmarks; release | Semver 1.0 |

---

## 13. Riscos e mitigação

| Risco | Prob. | Impacto | Mitigação |
|---|---|---|---|
| Scope creep (é um ecossistema inteiro) | Alta | Alto | Milestones estreitos; publicar crates marcados experimental; não começar por mobile |
| wasm tempo de compilação & tamanho | Média | Médio | islands; lto; cache; orçamentos em CI |
| Divergência SSR vs DOM (hydration) | Alta | Alto | Um só modelo; testes golden; dev error; shared serializer |
| HMR de Rust complexo | Alta | Médio | Faseado: CSS → templates → server restart stateful → hot-patch experimental |
| Cache invalidation bugs | Alta | Alto | Cache key explícita + tags; testes; headers de diagnóstico |
| Rust evolution (nightly APIs) | Média | Baixo | Pinned toolchain; não depender de features instáveis |
| Suporte iOS necessário no Mac | Certa | Médio | Timeline explícita; CI Mac opcional |
| Performance de compilação | Média | Alto | Perfis, cache, menor feature unification, mold/lld, cranelift quando estável |
| Concorrência com Leptos/Dioxus | Alta | Médio | Diferenciadores: fullstack + nativo sem WebView + styling + build slim |

---

## 14. Decisões tomadas (2026-12-27)

As 10 questões foram respondidas pelo owner; texto completo em **`docs/decisions.md`**
(D-01…D-14) e impacto arquitectural em **`docs/architecture-review-01.md`**.

1. Nomes: binário `ayas`, crate `ayas-cli`; repo `arcane-D7/ayas` (criado); crates `ayas-*`.
2. View: `rsx!` JSX-like (angle brackets), espelho da API HTML; `.rsx` como açúcar opcional.
3. Servidor: axum atrás da fachada `ayas-server`.
4. Styling: engine próprio compatível com Tailwind v4 + `StylePlugin` (Rust) e `@utility` (CSS).
5. Codec: JSON por omissão; codecs plugáveis; config em TOML.
6. Cache: CAS + manifestos semânticos (Merkle), store global cross-project.
7. Renderer: sob medida (`ayas-scene` + `ayas-gpu`), vello como primeiro rasterizador.
8. A11y: desde o MVP.
9. Licença: MIT OR Apache-2.0.
10. Monorepo `arcane-D7/ayas`; DSL/scripting fora do v1 (`ayas-script` no futuro).

---

## Apêndice A — medições (VM OCI ARM, rustc 1.95.0)

```
$ cargo build                    # default dev
Finished `dev` profile ... 47.15s        target: 271M
$ CARGO_PROFILE_DEV_DEBUG=0 cargo build
Finished `dev` profile ... 39.89s        target: 153M
$ CARGO_PROFILE_DEV_DEBUG=line-tables-only cargo build
Finished `dev` profile ... 41.73s        target: 219M
$ touch src/main.rs && CARGO_PROFILE_DEV_DEBUG=0 cargo build
Finished `dev` profile ... 0.69s
Kelor workspace: target/debug = 1.4G (deps 767M / incremental 416M / build 157M)
```

## Apêndice B — fontes

- Rust blog, "Experiment in reducing target directory size on nightly" (2026-08-18) — https://blog.rust-lang.org/inside-rust/2026/08/18/reducing-target-dir-size-on-nightly/
- Rust Project Goals 2026 — "Target directory size reduction" — https://goals.rust-lang.org/2026/target-dir-size.html
- The Cargo Book — "Optimizing Build Performance" — https://doc.rust-lang.org/cargo/guide/build-performance.html
- Next.js 16 blog (2025-10-21) — https://nextjs.org/blog/next-16 ; docs `cacheComponents` (2026-10) — https://nextjs.org/docs/app/api-reference/config/next-config-js/cacheComponents
- Coldforge, "Leptos vs Dioxus" (0.8.23 / 0.7.10) — https://coldforge.app/compare/leptos-vs-dioxus
- «Dioxus vs Yew vs Leptos in 2026» — https://pistack.xyz/posts/2026-08-29-dioxus-vs-yew-vs-leptos-rust-wasm-frameworks-comparison
- Leptos book — islands — https://book.leptos.dev/islands.html
- Tailwind CSS v4 + Oxide + LightningCSS (2026) — https://anhtu.dev/tailwind-css-4-and-the-oxide-engine-when-a-css-framework-is-rewritten-in-rust-1094
- crates.io: tailwind 0.7, lightningcss, tailwind-embed, tailwind-typed, tailwind-variants (verificados 2026-12-27)
- Docs Rust: `-Zembed-metadata`, perfis Cargo; crate `subsecond` (hot-patching Dioxus, experimental).

## Apêndice C — glossário

- **Shell / PPR**: HTML pré-renderizado (estático) com buracos ("holes") preenchidos no request.
- **Island**: componente interactivo que vai a WASM; o resto é HTML puro.
- **Server fn**: função Rust que corre no servidor e é chamada do cliente com tipos.
- **Cache Components**: API de cache por componente/função com tags e revalidação (Next 16).
- **Dirty rect / node**: região/nó que mudou e só essa é redesenhada.
- **CAS**: content-addressed storage (cache chaveada por hash do conteúdo).
