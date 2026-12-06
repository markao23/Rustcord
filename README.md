<div align="center">

# <img src="./assets/logo.png" width="36" align="absmiddle" /> Rustcord

**Plataforma de chat em tempo real construída 100% em Rust — do servidor WebSocket à interface nativa, sem Electron.**

![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust&logoColor=white)
![Status](https://img.shields.io/badge/Status-Em%20Desenvolvimento-E06C43)
![PRs Welcome](https://img.shields.io/badge/PRs-Bem--vindos-4ADE80)
![License](https://img.shields.io/badge/Licen%C3%A7a-MIT%20%2F%20Apache--2.0-blue)

<!-- Tire um print ou grave um GIF curto do app rodando, salve em assets/preview.png e descomente a linha abaixo -->
<!-- ![Preview do Rustcord](assets/preview.png) -->

</div>

---

## Por que o Rustcord?

O **Rustcord** nasceu para explorar até onde dá para construir uma plataforma de comunicação moderna inspirada na ergonomia do Discord usando **Rust puro de ponta a ponta**:

* **Leve e nativo:** interface renderizada diretamente com `eframe`/`egui`, sem o consumo de RAM de navegadores embutidos.
* **Identidade própria:** tema *Grafite & Cobre* centralizado em um design system dedicado (`src/ui/theme.rs`).
* **Protocolo único e tipado:** cliente e servidor compartilham exatamente os mesmos tipos (`ClientEvent` e `ServerEvent`), garantindo contratos verificados em tempo de compilação.
* **Zero fricção para testar:** um único `cargo run` sobe o servidor em background e abre o cliente — abrir uma segunda instância conecta automaticamente à primeira.

---

## Stack Tecnológica

| Camada | Tecnologia | Papel no Projeto |
|---|---|---|
| **Runtime Async** | `tokio` | Gerenciamento concorrente das conexões e ponte assíncrona do cliente |
| **Servidor HTTP/WS** | `axum` | API REST (`/health`, `/api/channels`) e Gateway WebSocket (`/ws/{channel_id}`) |
| **Estado Concorrente** | `dashmap` | Mapa de canais *sharded* com fan-out via `tokio::sync::broadcast` |
| **Interface Nativa** | `eframe` (`egui`) | Cliente desktop multiplataforma com layout em 3 colunas |
| **Cliente WebSocket** | `tokio-tungstenite` | Conexão assíncrona em thread isolada (UI sempre fluida) |
| **Protocolo & Logs** | `serde` + `tracing` | Serialização JSON tipada e observabilidade estruturada |

---

## Como Rodar Localmente

### Pré-requisitos
* [Rust e Cargo](https://www.rust-lang.org/tools/install) (versão `stable` recente)

### Executando o App (Servidor + Cliente juntos)

```bash
git clone [https://github.com/SEU-USUARIO/rustcord.git](https://github.com/SEU-USUARIO/rustcord.git)
cd rustcord
cargo run
```

Para simular uma conversa entre dois usuários na sua máquina, basta abrir um segundo terminal e rodar `cargo run` novamente — a segunda janela detecta a porta `3000` ativa e conecta direto no servidor já iniciado.

### Outros Modos

```bash
# Subir apenas o servidor dedicado (sem interface gráfica)
cargo run -- --server

# Rodar a suíte de testes de integração WebSocket
cargo test
```

---

## Arquitetura do Projeto

```text
rustcord/
├── Cargo.toml
├── src/
│   ├── main.rs          # Entrada principal (servidor embutido + UI ou modo --server)
│   ├── lib.rs           # Roteador Axum e ciclo de vida das conexões WebSocket
│   ├── protocol.rs      # Contrato JSON compartilhado (ClientEvent / ServerEvent)
│   ├── state.rs         # Gerenciamento concorrente das salas em memória
│   └── ui/
│       ├── mod.rs       # Configuração da janela nativa (eframe)
│       ├── app.rs       # Telas de login, sidebar, canais e feed de mensagens
│       ├── network.rs   # Worker Tokio em thread separada para não travar a UI
│       └── theme.rs     # Design system (cores, bordas, espaçamentos e avatares)
└── tests/
    └── chat_integration.rs  # Testes E2E com clientes WebSocket reais
```

---

## Roadmap

Acompanhe o que já funciona e onde você pode entrar para construir junto:

- [x] Gateway WebSocket concorrente com broadcast por canal
- [x] Cliente desktop nativo em Rust puro com tema *Grafite & Cobre*
- [x] Criação dinâmica de canais e agrupamento de mensagens por autor
- [x] Modo híbrido (`cargo run` sobe servidor + UI; `--server` sobe headless)
- [ ] Indicador visual de **"usuário está digitando..."** (evento já existe no protocolo!)
- [ ] Lista lateral de membros online por canal
- [ ] Persistência de histórico de mensagens (SQLite / PostgreSQL com `sqlx`)
- [ ] Autenticação de usuários (Argon2 + JWT no handshake WebSocket)
- [ ] Suporte a Markdown básico e blocos de código no chat
- [ ] Canais de voz com WebRTC (`str0m`)

---

## Como Contribuir

Contribuições de qualquer nível — de quem está começando em Rust até quem já manja de sistemas distribuídos — são muito bem-vindas!

### Boas ideias para o seu primeiro Pull Request
* Ligar o evento `ClientEvent::Typing` / `ServerEvent::UserTyping` já pronto no `protocol.rs` na barra de digitação do `app.rs`.
* Adicionar timestamps formatados nas mensagens recebidas.
* Melhorar a reconexão automática quando o servidor cair ou reiniciar.
* Carregar uma fonte customizada (como *Inter* ou *JetBrains Mono*) no `theme.rs`.

### Fluxo de contribuição

1. Faça um **Fork** deste repositório.
2. Crie uma branch descritiva para sua mudança:
   ```bash
   git checkout -b feat/indicador-digitando
   ```
3. Antes de abrir o PR, garanta que o código passa limpo na formatação, lint e testes:
   ```bash
   cargo fmt --check
   cargo clippy --all-targets
   cargo test
   ```
4. Faça o push e abra um **Pull Request** explicando o problema resolvido (se mudou algo visual, inclua um print!).

---

## Licença

Distribuído sob licença dupla **MIT** ou **Apache-2.0**, seguindo o padrão do ecossistema Rust. Veja os arquivos `LICENSE-MIT` e `LICENSE-APACHE` para mais detalhes.