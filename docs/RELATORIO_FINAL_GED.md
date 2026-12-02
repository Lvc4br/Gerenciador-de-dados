# Relatório de status GED — 2026-12-02

## Resultado

**PARCIAL.** Existe pacote Windows historico, mas a correcao atual do fluxo de importacao ainda nao foi compilada nem testada no Tauri. O aceite final GED permanece pendente.

## Baseline e preservacao

- Repositorio: `auditoria/ged`; branch `codex/phase0-ged`; HEAD de baseline `b0222c4` (`fix(ged): align Tauri API minor version`).
- Baseline iniciado limpo e sincronizado com `origin/codex/phase0-ged`; nao houve alteracao em `main`, push ou publicacao nesta etapa.
- Os cinco registros historicos em `ged.sqlite3` foram preservados. Nenhuma importacao/indexacao foi executada nesta etapa e nenhum documento original foi alterado.
- Toolchain local ausente: Node.js/npm, Rust/Cargo e MSVC. Portanto, build e testes automatizados nao foram executados para a alteracao atual.

## Correcao local

Em `apps/desktop/src/App.tsx`, o fluxo de importar pasta agora captura erros do seletor, impede acionamentos simultâneos, informa cancelamento sem chamar `scan_folder` e exige confirmação exibindo o caminho escolhido antes da indexação.

A causa exata do diálogo nativo ausente não foi reproduzida. A correção reduz o risco de iniciar indexação sem consentimento explícito do caminho, mas não comprova que o diálogo nativo abra corretamente.

A configuração do Tauri Dialog foi conferida: a dependência JavaScript está declarada em `package.json`, a dependência Rust em `Cargo.toml`, o plugin é registrado em `lib.rs` e a capability `default.json` contém `dialog:allow-open` e `dialog:allow-save`. A versão JavaScript efetivamente resolvida e o funcionamento do seletor em execução ainda não foram comprovados.

`git diff --check` não encontrou erros de whitespace ou avisos na verificação atual. Build Tauri e teste manual do diálogo continuam pendentes.

## Artefatos existentes (historicos, nao reconstruidos)

- Standalone: `GED-Windows-2026-11-30/ged-desktop.exe` — SHA-256 `DF69380E4EACB3665F377F2BB762BF9C6ABF81884BE32D8820FBC910316075E0`.
- NSIS: `GED-Windows-2026-11-30/bundle/nsis/GED - Gerenciador de Engenharia e Documentos_0.1.0_x64-setup.exe` — SHA-256 `FA5D0CCB3FE103CD10B3AB2BDA541293E9410FDFEF2E4117E0DD81C25E5E9379`.
- MSI: `GED-Windows-2026-11-30/bundle/msi/GED - Gerenciador de Engenharia e Documentos_0.1.0_x64_en-US.msi` — SHA-256 `769D295DEB12778EDD81F159858B24354CFC563F4F3F9BADA32D4CE412028705`.
- Referencia de build anterior: GitHub Actions run `46447517267`; nao e evidencia da versao com esta correcao.

## Validacao e pendencias

| Requisito | Evidencia atual | Status |
|---|---|---|
| Build React/Tauri e Rust para a correcao | Toolchain local ausente; workflow Windows existente exige atualizar branch remota | NAO VALIDADO |
| Abrir dialogo, selecionar e cancelar | Fluxo protegido no codigo; sem build atual para teste manual | NAO VALIDADO |
| Selecionar pasta vazia, sem permissao ou caminho invalido | Sem execucao em ambiente descartavel | NAO VALIDADO |
| Indexacao, SHA-256, pesquisa, filtros, historico e PDF | Evidencias anteriores sao historicas; sem regressao da versao atual | NAO VALIDADO |
| Persistencia, backup/restauracao e integridade SQLite | Artefato anterior teve smoke parcial; nao revalidado com a alteracao atual | NAO VALIDADO |
| Integridade dos originais e catalogo existente | Nenhuma operacao de escrita/importacao executada nesta etapa | PRESERVADOS |
| Windows 11 x64 e instalacao/desinstalacao | Sem teste atual | NAO VALIDADO |

## Acao necessaria para liberar o build

Autorizar explicitamente o push da correcao local para `codex/phase0-ged` e a execucao do workflow Windows existente. Depois do CI, validar seletor e cancelamento com diretorios descartaveis, sem tocar nos cinco registros existentes.
