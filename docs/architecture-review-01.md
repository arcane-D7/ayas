# Ayas — Architecture Review #1

| | |
|---|---|
| **Status** | Draft v1.0 — para revisão do owner |
| **Data** | 2026-12-27 |
| **Baseline** | `docs/PRD.md` v0.1 + `docs/decisions.md` (D-01…D-14) |
| **Autor** | Hermes (agente ArcaneD7) |
| **Veredicto** | PRD sólido; 9 mudanças recomendadas antes do M0 (ver §0) |

---

## 0. TL;DR — verdito e mudanças recomendadas

O PRD v0.1 está coerente com o estado da arte (Dez 2026) e as decisões do owner não o
contradizem. O que falta é **fechar as fronteiras** antes de escrever código, porque três
áreas — modelo de view/hidratação, engine de estilos e cache — têm detalhe insuficiente
para não gerarem retrabalho.

| # | Mudança | Onde |
|---|---|---|
| C-01 | Adicionar `ayas-elements` (schema HTML+ARIA) e `ayas-reactive` (signals) como crates L0 | §4.1 |
| C-02 | Substituir "`impl View` por renderer" por uma **IR concreta** (`Node`) partilhada pelos 3 renderers | §4.4 |
| C-03 | Fixar o **contrato de hidratação**: ids determinísticos por slot + regra de mismatch | §4.5 |
| C-04 | `ayas-server`: axum **privado**; a API pública só fala `http` (re-exportado) + tipos próprios | §4.6 |
| C-05 | Engine CSS: matriz de compatibilidade escrita + Tailwind CLI como oráculo em CI + corte do v1 | §4.7 |
| C-06 | Cache: CAS BLAKE3 + manifesto Merkle + índice SQLite; começar com `sccache` para deps Rust | §4.8 |
| C-07 | `ayas dev`: supervisão com **handoff de socket** + drain + hot-state em ficheiro | §4.9 |
| C-08 | Renderer nativo dividido em `ayas-scene` (puro, testável headless) + `ayas-gpu` (wgpu) | §4.11 |
| C-09 | Charter de desenvolvimento **mecanicamente imposto** (`xtask`) | §4.12 + `dev-charter.md` |

M0 fica com **9 crates seed + fachada** (em vez de 19): `ayas-elements`, `ayas-reactive`,
`ayas-core`, `ayas-macros`, `ayas-render-ssr`, `ayas-router`, `ayas-style`, `ayas-server`,
`ayas-cli`, `ayas`. Plano de 10 PRs em §5.

---

## 1. Âmbito e método

Entradas: PRD v0.1 (656 linhas, 18 secções), respostas do owner às 10 open questions
(`docs/decisions.md`, D-01…D-14), pesquisa de Dezembro 2026 (§2) e as medições já feitas
no VM (PRD Apêndice A).

Método: (a) validar as decisões contra o estado da arte; (b) procurar falhas de desenho e
edge cases não cobertos; (c) reformular a arquitectura em torno das decisões; (d) propor o
plano de implementação do M0 ao nível de PR.

---

## 2. Pesquisa — o que mudou desde o PRD v0.1

### 2.1 Sintaxe de view: o que existe

- **Leptos `view!`** — macro Rust: `if`/`for` nativos dentro da marcação, sem vocabulário
  HTML ao nível da sintaxe.
- **Dioxus `rsx!`** — JSX-like: `<div class: "x">`, atributos tipados (o crate
  `dioxus-html` valida cada atributo por tag), `if` em atributos, atributos crus entre
  quotes (`"data-count": "1"`), eventos `onXYZ` com closures, spreads (`..attrs`),
  fragments, iterators com `key`. Os atributos globais vêm por extension traits.
- **Yew `html!`** — JSX com angle brackets (`<div>…</div>`) dentro de macro Rust.

Conclusão: o parser angle-bracket em proc-macro é viável (Yew) e a validação
elemento→atributos por schema é viável e já provada (Dioxus). Adoptamos a forma JSX
(Yew) + a validação por schema de dados (Dioxus) + um schema único `ayas-elements`
(HTML WHATWG + WAI-ARIA). O `rsx!` devolve uma IR concreta (não um tipo associado).

### 2.2 Acessibilidade e o mapeamento HTML → plataformas

- W3C **Core-AAM** define as tabelas de mapeamento de papéis WAI-ARIA para as APIs de
  acessibilidade nativas; é a fonte de verdade para "que papel tem este elemento".
- **AccessKit** (schema `Role` + `Node` properties) tem adaptadores para winit, Android e
  iOS — é o alvo natural das plataformas nativas; no browser, o DOM real já produz a
  árvore nativa (o nosso trabalho é só escrever HTML correcto).

Conclusão: um único schema (`ayas-elements`) alimenta (1) a validação do `rsx!`, (2) o
mapeamento de papéis implícitos em `ayas-core::a11y`, (3) o adaptador AccessKit. Assim
não há duas tabelas de verdade — que era o risco de "a11y desde o MVP".

### 2.3 Tailwind v4 — a superfície que temos de cobrir

v4 é **CSS-first**: `@theme` (tokens), `@utility` (estáticas e funcionais com
`--value()`/`--modifier()`, `--default()`), `@custom-variant`, `@apply`, `@import
"tailwindcss"` (preflight), `@source`/`@source inline()` (safelist). Plugins JS legados só
via `@plugin "pkg"` (camada de compatibilidade). Não há config JS obrigatória em v4.

Conclusão: um engine "v4-compatible" é **um parser de CSS + uma gramática de utilities**;
o ponto de extensão é CSS-first (`@utility`/`@custom-variant`), com um trait Rust
`StylePlugin` para o que CSS não exprime (mapa de estilos nativo).

### 2.4 Servidor: axum vs actix (2026)

- As comparações de 2026 põem o **actix-web** à frente em throughput bruto e o **axum**
  muito perto (na ordem dos poucos %), com melhor ergonomia e ecossistema tower.
- axum é a escolha por defeito para APIs novas em 2026.

Conclusão: axum atrás de fachada continua a ser a proposta certa para "menor custo de
hardware com a melhor estabilidade": o custo de CPU difere pouco; o ganho está em tower
(limites, timeouts, tracing) e na ausência de stack HTTP própria para manter.

### 2.5 Cache de builds — estado da arte

- **Cargo** tem um goal 2026 para uma cache **cross-workspace** (2025: target-dir
  dividido em `artifact-dir` e `build-dir`; layout reorganizado por build unit; nightly em
  2026, estabilização pendente do layout).
- **sccache** — `RUSTC_WRAPPER`, cache local em disco/S3/GHA; trata do build-dir do
  Cargo; maduro.
- **kache** (open source 2026) — `RUSTC_WRAPPER` com content-addressing BLAKE3,
  hardlinks/reflinks e sync S3 — prova que o modelo CAS para artefactos rustc funciona.

Conclusão: não lutar contra o Cargo. A `ayas-cache` cobre **tudo o que o Cargo não cobre**
(CSS, WASM bundling, assets, manifests de rota, código gerado) e, para dependências Rust,
embrulha o **sccache** já existente (`RUSTC_WRAPPER`, com `SCCACHE_DIR` no store global);
o wrapper próprio `ayas-rustc` fica para quando a cache do Cargo estabilizar.

### 2.6 Peças do renderer (versões já verificadas no PRD)

`wgpu 31.0.1`, `vello 0.12.1`, `vello_hybrid 0.2.0`, `vello_cpu 0.5.0`, `taffy 0.17.0`,
`parley 0.14.0`, `accesskit_android 0.10.0`, `accesskit_ios 0.3.0`, `accesskit_winit 0.34.3`,
`winit 0.30.13`, `android-activity 0.6.2`, `objc2-ui-kit 0.3.2`. Conclusão: a afinagem é
no scene graph, diff, atlas e scheduler — não na abstração GPU. `vello` fica atrás de um
`trait Rasterizer`.

---

## 3. Findings sobre o PRD v0.1

### F-01 — [Alto] 19 crates no M0 é excesso de superfície

O PRD lista 19 crates sem dizer quais existem no primeiro milestone. Cada crate é um
`Cargo.toml`, uma API pública, CI, docs e uma versão. **Recomendação:** seed de 9 crates
+ fachada (§4.1); os restantes nascem quando o seu primeiro uso existir (regra: "uma
crate nasce no PR que a usa").

### F-02 — [Alto] `impl View` por renderer explode o tempo de compilação

"Uma árvore `view!` → 3 renderers" como trait genérico (associados por renderer) obriga a
monomorfizar todo o `rsx!` três vezes e prende a API aos tipos do renderer.
**Recomendação:** IR concreta `Node` (Rc + enum) partilhada; renderers consomem `&Node`
com `Iterator` de nós dinâmicos; `rsx!` *não* é genérico.

### F-03 — [Alto] Contrato de hidratação não está especificado

O PRD diz "SSR … hidratação" mas não define identidade de nós, nem o que é mismatch.
**Recomendação:** ids de slot gerados em compile-time (hash de ficheiro/linha/coluna +
posição), marcadores `data-ay="<id>"`; regra: em dev mismatch = erro com diff; em prod
= substituição do subtree + log. §4.5.

### F-04 — [Médio] Macros e schema

`ayas-macros` tem de ser **proc-macro pura** (só `syn`/`quote`/`proc-macro2` +
`ayas-elements` como dados; nunca depender de runtime crates) e resolver o caminho da
crate via `proc-macro-crate` (para funcionar com rename). Erros com `syn::Error` + spans;
testes `trybuild` com snapshot de mensagens.

### F-05 — [Alto] A fronteira da fachada do servidor não está fechada

O PRD diz "axum atrás de uma fachada" mas não diz o que a API pública pode expor.
**Recomendação:** tipos públicos = `ayas::http::{Method, StatusCode, HeaderMap, Request,
Response, Body}` (re-export do crate `http`/`http-body` como vocabulário) + tipos próprios;
`axum`, `tower`, `hyper` ficam `pub(crate)`. Escape hatch: feature `axum-compat`.

### F-06 — [Alto] O engine CSS é a maior incerteza

"Tailwind-v4-compatible" sem matriz de compatibilidade é um convite a prometer o mundo.
**Recomendação:** matriz escrita (tokens, utilities core, variantes, valores arbitrários,
preflight, `@apply`), testes de contrato contra o CLI oficial (oráculo, CI-only) e um
corte explícito do que fica fora do v1 (§4.7).

### F-07 — [Médio] A regra dos 600 linhas precisa de execução mecânica

Uma regra sem gate é uma sugestão. **Recomendação:** `cargo xtask lint` falha se um
ficheiro escrito à mão exceder 600 linhas; excepção só com cabeçalho `@generated`.
Ficheiros gerados (`ayas-elements` tabelas) são marcados e não contam.

### F-08 — [Alto] O modelo do cache não tem layout nem política

O PRD diz "CAS, LRU, quota". Falta: que chaves, que ficheiros, que índice, que
concorrência, quem apaga. **Recomendação:** §4.8 (BLAKE3 + zstd + SQLite WAL + hardlink/
reflink + GC por quota com `refs` por projecto; lock por ficheiro; escrita atómica).

### F-09 — [Médio] "Hot-state restart" sem mecanismo

Relançar o servidor de dev sem derrubar conexões precisa de socket herdado; preservar
estado precisa de sítio onde o guardar. **Recomendação:** supervisor + descriptor passado
por SCM_RIGHTS (Unix) / handle duplicado (Windows); drain com deadline; `HotState`
serializado em `.ayas/dev/hotstate.bin` (postcard), só em dev.

### F-10 — [Médio] Renderer nativo precisa de ser testável sem GPU

Se `ayas-render-gpu` for um monólito wgpu, não há testes em CI sem driver. **Recomendação:**
separar `ayas-scene` (layout taffy + display list + diff; testes headless, sem GPU) de
`ayas-gpu` (backend). Snapshots de display list (insta) e de imagem só numa job com
lavapipe quando existir.

### F-11 — [Alto] A11y como gate, não como intenção

Sem schema e sem teste, "a11y no MVP" vira dívida no primeiro sprint. **Recomendação:**
`ayas-elements` inclui papel implícito + atributos ARIA permitidos por papel; `ayas lint
a11y` (dev) e teste de snapshot da árvore `a11y` no `ayas-test-support`; critério de saída
do M1: "todo o elemento interactivo tem nome acessível".

### F-12 — [Médio] Segurança do payload de hidratação e CSP

O PRD menciona escape, mas não o modelo. **Recomendação:** serialização de props só com
`serde_json` + escape de `<`, `/`, U+2028/2029; nonce por resposta para os scripts de
hidratação; CSP gerada por omissão (`default-src 'self'`); `#[server]` CSRF por `Origin`/
`Sec-Fetch-Site` por omissão; nenhum segredo atravessa o build do cliente (o macro falha
se um `#[server]` fn usar um tipo marcado `server-only`).

### F-13 — [Baixo] Versionamento/release e MSRV

**Recomendação:** D-12/D-13 (stable pinada, MSRV = stable−2, edição 2024, versão única de
workspace 0.x, `CHANGELOG.md` obrigatório em PR com mudança pública).

### F-14 — [Médio] O modelo de capabilities da plataforma não está definido

`Platform` tem uma lista de métodos mas não um contrato de "o que está disponível".
**Recomendação:** `Capabilities { touch, pointer, hover, ime, a11y, back_gesture,
safe_area: bool/… }` devolvido em runtime e reflectido em features; o core nunca tem
`cfg(target_os)` — só adapters.

---

## 4. Arquitectura v1.1 (refinada)

### 4.1 Grafo de crates em camadas

| Camada | Crate | Responsabilidade | Depende de |
|---|---|---|---|
| L0 | `ayas-elements` | schema gerado: elementos HTML, atributos, papéis implícitos, ARIA, eventos | — |
| L0 | `ayas-reactive` | signals (`Copy`), scopes/owners, memos, efeitos | — |
| L0 | `ayas-core` | IR `Node`, `Attr`, `Listener`, `Key`, ids, erros, modelo `a11y` | elements, reactive |
| L0 | `ayas-platform` | traits `Platform` + `Capabilities` (sem código de SO) | — |
| L1 | `ayas-macros` | `rsx!`, `rsx_file!`, `#[server]`, `#[island]`, `#[cache]` | elements (dados) |
| L1 | `ayas-router` | scan file-based, match, paths tipados | core |
| L1 | `ayas-render-ssr` | HTML em streaming, escape, holes, marcadores | core |
| L1 | `ayas-render-dom` | patcher DOM + hidratação (wasm32) | core |
| L1 | `ayas-scene` | estilo → taffy → display list → diff (headless) | core |
| L1 | `ayas-gpu` | backend wgpu: pipelines, atlas, layers, scheduler | scene, platform |
| L1 | `ayas-style` | scanner, `@theme`, gramática de utilities, emit CSS, mapa nativo, plugins | — |
| L1 | `ayas-cache` | CAS BLAKE3, manifestos Merkle, índice SQLite, GC | — |
| L1 | `ayas-assets` | pipeline de assets, manifest, hash, embed | cache |
| L2 | `ayas-server` | fachada axum: SSR, API routes, server fns, SSE/WS, middleware | core, router, render-ssr, cache, assets |
| L2 | `ayas-build` | orquestração de build, codegen de rotas, perfis, doctor | cache, style, router |
| L2 | `ayas-dev` | watcher, HMR, overlay, supervisor | build, server |
| L2 | `ayas-cli` | binário `ayas` | build, dev, server |
| L2 | `ayas` | fachada + prelude (feature-gated) | core, macros, render-ssr, server, render-dom |
| L3 | `ayas-desktop` | host winit + wgpu | gpu, platform |
| L3 | `ayas-android` | host android-activity + ndk + jni | gpu, platform |
| L3 | `ayas-ios` | host objc2 | gpu, platform |
| L3 | `ayas-edge` | SSR em wasm32-wasip1 | server, render-ssr |

M0 = **9 crates seed + fachada**: elements, reactive, core, macros, render-ssr, router,
style, server, cli, ayas. `ayas-scene/gpu`, `render-dom`, `cache`, `assets`, `build`,
`dev`, `platform`, adapters nascem nos milestones M1–M5 (PRD §12), cada um no PR que o usa.

### 4.2 Lei de dependências

1. Só se pode depender para **baixo** (L0 ← L1 ← L2 ← L3); nunca o contrário.
2. `ayas-core` não depende de macro, de SO nem de async runtime.
3. `ayas-macros` nunca depende de crates de runtime (só `syn`/`quote`/`proc-macro2` +
   `ayas-elements`).
4. Nenhum crate L0/L1 tem `axum`/`tokio` nas deps (async só em `ayas-server`/`build`/`dev`).
5. Verificação mecânica: `cargo xtask check-deps` lê `cargo metadata` e falha em arestas
   proibidas (matriz em `xtask/src/deps.rs`).

### 4.3 A superfície `rsx` (D-02)

```
rsx! {
    <main class="mx-auto max-w-3xl p-6">
        <h1 class="text-2xl font-semibold">"Ayas"</h1>
        <p class="text-sm text-muted">{move || format!("clicks: {}", count.get())}</p>
        <button class="btn" onclick={move |_| count.update(|n| *n += 1)}
                aria-label="Incrementar">"+"</button>
        <Show when={move || count.get() > 3}>
            <p role="status">"Mais de 3"</p>
        </Show>
    </main>
}
```

Regras do parser (v1):

- Elementos HTML em minúsculas (vêm do schema); componentes em PascalCase
  (`<Counter n=3 />`); fragmentos `<>…</>`.
- Atributos: `nome="literal"`, `nome={expr}`, booleanos (`disabled`), spreads `{..attrs}`,
  `if` em valor (`class={if on { "is-on" } }`). `class` pode repetir-se (concatena).
- Nomes com hífen (`aria-label`, `data-*`) aceites pelo lexer; `aria-*`/`role` validados
  contra o schema (atributo ARIA não permitido no papel = erro com sugestão).
- Eventos: `onclick`, `oninput`, … (API HTML), valor é closure `FnMut(Event)`.
- Filhos: elementos, `"texto"`, `{expr}` (aceita `impl Into<Node>`), `if`/`for` em `{…}`.
- Controlo de chaves: `for` com `key={…}` obrigatório em listas de elementos.
- `.rsx`: `ayas::rsx_file!("ui/card.rsx")` lê o ficheiro com o mesmo parser (o watcher do
  `ayas dev` tem de observar `*.rsx`). Default da documentação: `rsx!{}` inline
  (rustfmt, spans, rust-analyzer). `.rsx` é açúcar, não uma segunda linguagem.
- Erros: `syn::Error` com span no token; snapshot tests `trybuild`.

### 4.4 IR `Node` e o contrato dos renderers

```rust
#[derive(Clone)]
pub struct Node(Rc<NodeData>);

pub enum NodeData {
    Element { tag: ElemId, attrs: Vec<Attr>, listeners: Vec<Listener>, children: Vec<Node>, key: Option<Key> },
    Text(Cow<'static, str>),
    Static(Node),                       // subtree imutável (construído uma vez)
    Dynamic(Rc<dyn Fn() -> Node>),      // slot reactivo: avalia + subscreve
    Fragment(Vec<Node>),
}
```

- `rsx!` produz `Node`; **não há** trait genérico por renderer na API pública.
- Renderer é um consumidor: `SsR` escreve bytes; `Dom` cria/actualiza nós; `Scene` constrói
  a árvore de layout. Cada um recebe a mesma IR.
- `Dynamic` é o único ponto reactivo; o renderer guarda o `Node` afectado e re-avalia
  apenas esse slot (dirty tracking por slot, não por árvore).
- Conformidade: `ayas-test-support` define uma suite comum (elemento, atributo, texto,
  condicional, lista com chave, evento) que todos os renderers têm de passar.

### 4.5 Contrato de hidratação (C-03)

1. O macro atribui a cada `Dynamic`/elemento de fronteira um `SlotId: u64` =
   `blake3(file ‖ line ‖ col ‖ counter)` (compilado na mesma fonte para server e wasm).
2. SSR emite `data-ay="<hex>"` no elemento; texto dinâmico emite `<!--ay:<hex>-->`.
3. O cliente percorre o DOM, associa `data-ay` → slot e liga o closure; não re-renderiza.
4. Mismatch (id em falta/extra/tipo diferente): **dev** = erro com diff do subtree;
   **prod** = re-renderiza o subtree e regista (não rebenta).
5. Payloads: JSON com escape de `<`, `/`, U+2028/2029; nunca HTML cru interpolado.

### 4.6 Fachada do servidor (C-04)

```rust
// API pública de ayas-server (axum fica privado)
let app = Router::new()
    .page("/", pages::index)
    .route(Method::GET, "/api/todos", api::todos::list)
    .server_fns::<TodosApi>();

Server::new(app)
    .state(state)
    .timeout(Duration::from_secs(30))
    .body_limit(1 << 20)
    .compression([Encoding::Zstd, Encoding::Brotli])
    .serve("0.0.0.0:3000").await?;
```

- Público: `ayas::http::*` (crate `http`), `HeaderMap`, `StatusCode`, `Body`.
- Privado: `axum::Router`, `tower::Layer`, `hyper` — só em `ayas-server`; interop opcional
  via feature `axum-compat` (para usar `tower-http` layers externos).
- Runtime: `tokio` com features mínimas, `worker_threads = min(cores, 8)`, `TCP_NODELAY`,
  HTTP/1.1 + HTTP/2 auto; shutdown gracioso com deadline; `tracing` + `Server-Timing`.

### 4.7 Engine de estilos — pipeline e extensão

```
fontes (rs/rsx/css)
  → Scanner (por ficheiro, cacheado por hash)  → tokens de classe
  → ClassIR (variantes │ utility │ valor │ modifier)
  → Resolver (tema, @theme, utilities de plugins)
  → AST CSS (lightningcss) → minify → hash → style.<hash>.css
  → na SSR: conjunto de classes usadas → critical CSS por rota
  → no nativo: ClassIR → StyleDesc (subconjunto documentado)
```

Extensão:

```rust
pub trait StylePlugin: Send + Sync + 'static {
    fn name(&self) -> &'static str;
    fn theme(&self, theme: &mut Theme) {}
    fn utilities(&self, reg: &mut UtilityRegistry) {}
    fn variants(&self, reg: &mut VariantRegistry) {}
    fn native_map(&self, map: &mut NativeStyleMap) {}
}
```

- Registro em `ayas.toml` (`[[style.plugins]]`); CSS-first (`@utility`, `@custom-variant`)
  é o formato de plugin preferido.
- **Fora do v1**: `@plugin` de plugins JS legados (aviso), `corePlugins`, `separator`.
- Matriz de compatibilidade v1: tokens + escala de espaçamento + cores (oklch) + tipografia
  + flex/grid + radius/shadow + variantes (hover/focus-visible/active/disabled/dark/
  responsive/aria-*/data-*/group-*/peer-*) + valores arbitrários.
- **Oráculo**: em CI, para cada fixture comparamos o nosso CSS com o do CLI Tailwind v4
  (normalizado). Sem oráculo, "compatível" é opinião.
- Determinismo: ordem por camadas (`theme`, `base`, `utilities`, `variants`), hash estável.

### 4.8 Cache (C-06)

```
~/.ayas/cache/
  index.db            SQLite (WAL): objects(hash BLOB PK, kind, size, created, last_used, refs)
                                     manifests(key BLOB PK, json, kind, created, last_used, refs)
  objects/ab/cdef…    blob zstd (BLAKE3, sharded por 1 byte)
  tmp/                escrita atómica (tmp + rename)
```

Manifesto (a "árvore semântica"):

```json
{ "v": 1, "kind": "css|wasm|asset|codegen|rustc-unit",
  "toolchain": "rustc 1.95.0 (…)", "target": "aarch64-unknown-linux-gnu",
  "inputs": {"src/a.rs": "blake3:…"}, "deps": ["blake3:…"],
  "outputs": ["blake3:…"] }
```

- Chave = BLAKE3 do JSON canónico (ordem fixa de campos).
- Materialização: hardlink → reflink (FICLONE) → cópia; escrita atómica.
- GC: quota global (`ayas.toml`), LRU por `last_used`, protegidos os `refs` de projectos
  activos; `ayas clean --cache`.
- Concorrência: lock por chave (flock); 2 processos a construir a mesma chave = um espera.
- Rust deps: **sccache** (`SCCACHE_DIR=~/.ayas/cache/sccache`) na v1; `ayas-rustc` próprio
  depois da cache do Cargo estabilizar (D-06).
- "dedupe entre projectos": o store é global → N projectos com as mesmas deps ocupam o
  espaço da união, não da soma (reportado no `ayas doctor` como `dedupe ratio`).

### 4.9 Dev loop e HMR (C-07)

- `ayas dev` = **supervisor** que faz bind do listener e passa o descriptor ao filho do
  servidor (SCM_RIGHTS em Unix; handle duplicado em Windows); rebuild → nasce novo filho
  → health-check → drain do antigo (sinal + deadline) → o antigo sai.
- Estado: `#[ayas::hot_state]` / `HotState<T>` (só dev); serializa em
  `.ayas/dev/hotstate.bin` (postcard) ao drenar e restaura no arranque (opt-in).
- CSS: troca de `<link>` por WS (sem reload). Views: rebuild wasm incremental + troca do
  módulo por `import(url#hash)`. Erros: overlay HTML + rustc JSON (span clicável).
- Watch: `notify` + debounce 30–100 ms; ignora `.ayas/`, `target/`, `.git/`; observa
  `.rsx`; remoção de rota = remoção sem restart total.

### 4.10 Pipeline de a11y (C-08/D-08)

1. `ayas-elements` gera, do WHATWG HTML + WAI-ARIA: papel implícito por elemento,
   atributos ARIA permitidos por papel, atributos globais, eventos.
2. `ayas-core::a11y` constrói `A11yNode { id, role, name, value, state, children }` a
   partir de `Node` + atributos (nome = `aria-label` → texto → `title` → placeholder).
3. DOM: HTML real (o browser faz o resto). GPU: `accesskit` adapter (desktop/android/ios).
4. Gates: snapshot insta por componente; `ayas lint a11y` em dev (elemento interactivo sem
   nome, `role` inválido, `aria-*` proibido no papel); teste de foco/teclado na suite comum.

### 4.11 Renderer nativo em duas camadas (C-08)

- `ayas-scene` (sem GPU): estilo resolvido → taffy → `LayoutResult` → display list
  (ops: rect/rrect/sombra/texto/glifo/imagem/clip/layer) → diff → dirty rects. Testes
  headless com `insta` sobre a display list.
- `ayas-gpu`: wgpu 31 — pipelines, atlas de glifos, caching de layers, frame pacing
  (vsync/present mode), recuperação de device/surface perdido.
- `trait Rasterizer`: `vello` (compute) → `vello_hybrid` (GLES) → `vello_cpu`.
- Texto: `parley` (shaping) + atlas próprio; IME e a11y via `ayas-platform`.

### 4.12 Gates (C-09) — ver `docs/dev-charter.md`

`cargo xtask ci` = fmt + clippy `-D warnings` + nextest + doctests + trybuild + insta +
`check-deps` + `check-size` (≤600 linhas) + `cargo-deny` + build wasm +
`a11y snapshots` + `docs -D warnings`. Benchmarks à parte (`cargo xtask bench`).

---

## 5. Complemento à proposta de implementação — M0

Objectivo: `ayas new hello && ayas dev` serve HTML estilizado (SSR), com `rsx!` e classes
Tailwind-like; `cargo xtask ci` verde. 10 PRs, por ordem; cada um fecha com o gate.

| PR | Título | Crates | Saída |
|---|---|---|---|
| 1 | `chore: workspace bootstrap + xtask + ci` | root, xtask | workspace, toolchain, licenças, charter, `cargo xtask ci` |
| 2 | `feat(elements): html + aria schema generator` | ayas-elements | schema gerado + testes; sem dependências |
| 3 | `feat(reactive): signals, scopes, memos` | ayas-reactive | testes; `Copy` handles; docs |
| 4 | `feat(core): Node IR, attrs, events, a11y node` | ayas-core | testes + snapshots a11y |
| 5 | `feat(macros): rsx! parser + schema errors` | ayas-macros | trybuild snapshots; spans |
| 6 | `feat(render-ssr): Html renderer + escaping` | ayas-render-ssr | insta snapshots; suite comum |
| 7 | `feat(router): file routes + typed paths` | ayas-router | teste com fixture `app/` |
| 8 | `feat(style): theme + utility grammar v0` | ayas-style | golden vs fixtures Tailwind |
| 9 | `feat(server): axum façade + SSR dispatch` | ayas-server | integration test (tower::ServiceExt) |
| 10 | `feat(cli): ayas new / dev / build` | ayas-cli | `ayas new hello && ayas dev` OK |

Estrutura de ficheiros (root):

```
ayas/
├── Cargo.toml            [workspace] members = crates/*, examples/*, xtask
├── rust-toolchain.toml   stable + componentes (rustfmt, clippy)
├── rustfmt.toml  clippy.toml  deny.toml  .gitignore  .editorconfig
├── LICENSE-MIT  LICENSE-APACHE  README.md  CONTRIBUTING.md  SECURITY.md  CHANGELOG.md
├── crates/ayas-*/        src/lib.rs (≤600 linhas) + tests/
├── xtask/                ci | check-deps | check-size | bench
├── examples/hello/
└── docs/                 PRD.md  architecture-review-01.md  decisions.md  dev-charter.md
```

Definição de "done" de cada PR: código + testes + docs de API (`missing_docs = deny`) +
`cargo xtask ci` verde + CHANGELOG se aplicável. Sem excepções.

---

## 6. Pontos para o owner (pequenos, não bloqueiam M0)

1. `onclick` (API HTML, proposto) vs `on:click` (Leptos/Solid) — recomendo `onclick`.
2. `.rsx` como açúcar opcional via `rsx_file!` (proposto) vs sintaxe separada — recomendo açúcar.
3. `style="..."` inline no v1? (proposto: sim, para escape hatch).
4. `ayas-reactive` como crate próprio (proposto) vs dentro de `ayas-core`.
5. i18n: fora do v1 (proposto) — entra em `ayas-router` mais tarde.
6. Telemetria: desligada por omissão, opt-in (proposto).
7. crates.io: falta token — `cargo login` e publicado o placeholder `ayas` (0.0.1) + `ayas-cli`.

---

## 7. Fontes

- Dioxus `rsx!` docs — https://docs.rs/dioxus/latest/dioxus/prelude/macro.rsx.html
- Dioxus html attributes (extensions, define_elements) — https://github.com/DioxusLabs/dioxus/blob/main/packages/html/README.md
- Tailwind v4 functions & directives — https://tailwindcss.com/docs/functions-and-directives
- Tailwind v4 custom styles (`@utility`, `@custom-variant`) — https://tailwindcss.com/docs/adding-custom-styles
- W3C Core-AAM 1.2 — https://www.w3.org/TR/core-aam-1.2/
- AccessKit architecture — https://github.com/AccessKit/accesskit/blob/main/ARCHITECTURE.md
- axum vs actix (2026) — https://rustify.rs/articles/rust-axum-vs-actix-web-2026 ; https://sharpskill.dev/en/blog/rust/rust-actix-web-vs-axum-comparison
- Cargo cross-workspace cache goal — https://goals.rust-lang.org/2026/cargo-cross-workspace-cache.html
- sccache local cache — https://github.com/mozilla/sccache/blob/main/docs/Local.md
- kache (content-addressed rustc cache) — https://ninja.kunobi.com/blog/what-kache-actually-caches
- Rust target-dir size (Rust blog 2026-08) — citado em PRD Apêndice B
