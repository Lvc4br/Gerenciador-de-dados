# Motor local, IPC e contratos internos

## 1. Papel do backend

No GED desktop, o backend implementado é um **motor local Rust/Tauri**, não um servidor remoto obrigatório. A interface React comunica-se com comandos Tauri. O indexador Python continua experimental e não é sidecar do aplicativo. O instalador ainda precisa ser validado antes de afirmar que o usuário não precisa instalar dependências.

## 2. Contrato de comunicação

No código atual, seleção de pasta, catálogo, varredura e extração textual de PDF usam comandos Rust/Tauri; varredura e PDF executam em `spawn_blocking` e emitem progresso onde implementado. Comparação, extração DWG e exportação ainda são capacidades futuras, não jobs disponíveis.

Contrato futuro proposto (não representa comandos já entregues):

- `start_scan(root_id, options) -> job_id`
- `get_job(job_id) -> JobStatus`
- `cancel_job(job_id) -> CancelResult`
- `search(query, filters, sort, cursor) -> SearchPage`
- `get_document(document_id) -> DocumentDetail`
- `get_preview(version_id) -> PreviewDescriptor`
- `compare_versions(version_a, version_b) -> ComparisonJob`
- `export_selection(selection, format, options) -> ExportJob`

Os comandos existentes devem validar caminhos e IDs no backend; não aceitar caminho arbitrário da interface sem validação. Cancelamento/checkpoint ainda não está implementado.

## 3. Estrutura futura do motor Python (ainda não integrada)

```text
engine/
  ged_engine/
    main.py                # inicialização do sidecar
    ipc/                   # protocolo, autenticação efêmera e eventos
    core/
    catalog/
    ingestion/
    metadata/
    taxonomy/
    findings/
    search/
    comparison/
    recommendations/
    preview/
    exports/
    adapters/
    db/
    workers/
    tests/
```

## 4. Banco local

SQLite com foreign keys, WAL quando apropriado, FTS5, índices e migrações versionadas. SQLAlchemy 2 pode fornecer camada de persistência comum. O catálogo não deve guardar o conteúdo binário de todos os documentos em BLOB: os originais permanecem no filesystem e o banco guarda caminho, hash, tamanho e metadados.

Tabelas principais: projects, documents, document_locations, document_versions, extractions, metadata_values, taxonomies, findings, document_relations, ingestion_jobs, export_jobs, audit_events e settings.

## 5. Modelo futuro de job persistente

Estados: queued, running, succeeded, partial, failed, cancelled. Cada job guarda progresso, itens processados, erros por arquivo, duração, versão do pipeline e timestamps. Retomar varredura não deve duplicar registros. Cancelamento deve ser cooperativo e seguro.

## 6. Endpoints/ações de domínio

| Ação | Descrição |
|---|---|
| projects.list/create/update | Cadastro de obras |
| roots.add/list/verify | Pastas indexadas e verificação de caminhos |
| scan.start/status/cancel | Varredura e indexação |
| documents.list/detail | Explorador e detalhes |
| documents.reveal_in_folder | Abrir localização no Explorer do Windows |
| documents.open_original | Abrir no aplicativo associado, mediante ação do usuário |
| metadata.correct/verify | Correção e validação de metadados |
| findings.list/review | Revisão de divergências |
| search.query | Busca textual e filtros |
| comparison.start/result | Comparação |
| recommendations.query/feedback | Recomendações |
| exports.start/status/open | Exportação e localização do resultado |
| backup.create/restore | Backup e recuperação do catálogo |

## 7. Segurança de IPC

Se o sidecar usar HTTP loopback:
- Bind exclusivo em 127.0.0.1.
- Porta dinâmica e token aleatório por execução.
- Validar origem e limitar métodos/rotas.
- Não aceitar conexões de outras máquinas.
- Encerrar sidecar e invalidar token ao fechar o app.
- Nunca expor a porta em firewall/rede.

Preferir pipe/socket local quando viável. Segredos não devem aparecer em logs.

## 8. Testes

- Unitários para regras, parser, hash e normalização.
- Integração para SQLite e migrações.
- Fixtures reais anonimizadas: CSV AB20A, PDF, DOCX, XLSX e DWG de teste.
- Testar caminhos longos, caracteres acentuados, rede indisponível, disco removido, arquivos duplicados e corrompidos.
- Testar cancelamento, retomada e encerramento inesperado.
- Testar instalação limpa e atualização no Windows.


## 9. Sugestões de metadados pelo nome do arquivo (desktop atual)

O fluxo de revisão inicial é executado no backend Rust/Tauri, diretamente no banco SQLite do desktop. O parser Python/CLI continua disponível para diagnóstico e desenvolvimento, mas não é a fonte de dados da tela desktop.

Comandos Tauri:
- `list_filename_suggestions(status, search, limit, offset)`: retorna sugestões com nome e caminho do arquivo, projeto provável, disciplina, número, revisão, confiança e situação.
- `review_filename_suggestion(id, decision)`: registra `accepted` ou `rejected`; somente sugestões pendentes podem ser revisadas.

A tabela `filename_suggestions` possui chave única por arquivo e versão do parser. Reindexar com os mesmos valores preserva a decisão humana; quando os valores extraídos mudam, a situação volta para `pending`. A análise usa somente o nome do arquivo e nunca abre ou altera o original.

A aceitação atual registra a decisão, mas não promove os campos para os metadados oficiais nem cria associação automática a projeto. Essa promoção exige uma etapa própria de comparação com carimbo/cadastro e trilha de auditoria.


### Aplicação de metadados aceitos e auditoria

- `apply_accepted_filename_suggestion(id)`: permite promover uma sugestão já aceita para `confirmed_document_metadata`.
- A promoção ocorre em transação SQLite e mantém a origem em `source_suggestion_id`.
- `metadata_audit_log` registra criação/atualização, valores anteriores e novos em JSON, identificador local do ator e data/hora.
- O botão de aplicação é separado da aceitação. Assim, o engenheiro pode aceitar primeiro e aplicar em outro momento.
- A aplicação não cria vínculo de projeto, não altera o arquivo original e não substitui os dados importados dos CSVs.

A listagem de sugestões também consulta `drawing_metadata` por nome de arquivo e devolve `titleblock_internal_number`, `titleblock_artesp_number` e `titleblock_title` para conferência lado a lado. Quando não há correspondência importada, esses campos são nulos; isso não é tratado como divergência confirmada.


## Extração e pesquisa de conteúdo PDF no desktop

O executável usa a biblioteca Rust `pdf-extract` no backend Tauri. A extração é executada em tarefa de background e não altera o arquivo original.

- Comando Tauri `extract_pdf_text(fileId)`: localiza o documento indexado, exige status `indexed`, valida a extensão PDF, confere o SHA-256 do arquivo físico e só então extrai o texto.
- Comando Tauri `extract_pending_pdf_text(limit)`: processa PDFs ainda não extraídos ou cujo hash mudou. A interface solicita lotes de até 50 documentos; o backend limita cada chamada a 200.
- `list_files(searchInContent=true)`: quando habilitado, combina a busca de nome/caminho com os IDs encontrados em `document_text_fts`, retorna um trecho de contexto e informa se o texto armazenado corresponde ao SHA-256 atual.
- Migrations 6 e 7 criam `extracted_document_text` e a tabela FTS5 externa `document_text_fts`, com triggers para manter inserções, atualizações e remoções sincronizadas; também registram total de páginas e páginas com texto.
- Limites atuais: 200 MB por PDF, 5.000 páginas e 10 milhões de caracteres extraídos. A checagem SHA-256 impede usar resultado de um arquivo que mudou após a última varredura.
- PDFs sem texto selecionável são salvos com conteúdo vazio e sinalizados como `needs_ocr`; OCR não está incluído nesta etapa.
- O parser também propõe número de desenho, revisão e título quando encontra padrões explícitos no texto. As propostas ficam separadas dos metadados confirmados, recebem uma pontuação heurística não calibrada (não é probabilidade de acerto) e aparecem na tela Revisão junto às evidências do nome e do carimbo. Se o nome não gerar sugestão, uma sugestão de origem `pdf_content` pode ser criada. Nenhum campo é confirmado automaticamente.

O extrator Python `ged_indexer.pdf` e os comandos CLI documentados anteriormente permanecem experimentais e independentes. Eles não são utilizados pelo executável desktop, que usa o banco SQLite próprio do aplicativo.

## Estado de implementação autoritativo

- Desktop atual: Tauri 2 + React/TypeScript + comandos locais Rust + SQLite/FTS5.
- Python: CLI/protótipo independente; não empacotado nem conectado como sidecar.
- `scan_folder` persiste estado da execução, mas ainda não expõe `job_id`, cancelamento, checkpoint ou retomada.
- Para funcionalidades entregues, consultar `README.md`, `ARCHITECTURE.md` e `TECHNICAL_AUDIT.md`; este documento mantém os contratos futuros acima como proposta.
