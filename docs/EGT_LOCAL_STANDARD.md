# Diretriz EGT — Gerenciador Eletrônico de Documentos (GED)

**Situação:** diretriz local aprovada para o desenvolvimento atual.  
**Branch de referência:** `codex/phase0-ged`.

## 1. Finalidade

O GED é uma aplicação desktop destinada a organizar, indexar, localizar, consultar e apoiar a análise de documentos técnicos e desenhos de engenharia da EGT.

O GED é separado do Cadastro Índice Obras (CIO): o GED trata documentos e desenhos; o CIO trata tabelas de engenharia.

## 2. Plataforma e operação

- Aplicativo desktop para Windows x64.
- Distribuição por executável/instalador Windows.
- Operação local-first; as funções essenciais devem funcionar offline.
- Internet não é requisito de execução.
- Catálogo e índices locais podem utilizar SQLite, conforme a arquitetura implementada.
- Arquivos originais devem permanecer preservados; leitura e indexação não podem alterá-los.
- Backups e restauração do catálogo devem ser verificáveis.
- O tamanho de até 100 MB é uma meta de referência do padrão EGT, não um resultado já comprovado para o GED.

## 3. Escopo atual

- Seleção autorizada de pastas e arquivos.
- Indexação e catalogação local.
- Hash e proveniência dos arquivos.
- Extração de texto e metadados conforme formatos efetivamente suportados.
- Pesquisa, filtros, revisão humana e consulta de divergências.
- Histórico e comparação quando implementados e validados.
- Backup, restauração e auditoria das operações relevantes.

Alertas automatizados são evidências para análise humana; não substituem a avaliação do engenheiro responsável.

## 4. Fora do escopo atual

Não desenvolver nesta etapa:

- Versão web ou SaaS.
- API acessível pela internet.
- Sincronização com servidor corporativo.
- Banco de dados corporativo central.
- Integrações remotas com SharePoint, Autodesk Construction Cloud ou serviços de IA em nuvem.
- Envio automático de documentos para serviços externos.

A possibilidade de acesso remoto, colaboração multiusuário, servidor central ou integração web deverá ser discutida separadamente e aprovada antes de qualquer especificação ou implementação. Não constitui compromisso do roadmap atual.

## 5. Segurança e privacidade local

- Permissões mínimas para acesso a arquivos e diretórios.
- O usuário deve selecionar ou autorizar as raízes que serão indexadas.
- Não executar macros, scripts ou conteúdo ativo dos documentos.
- Processar arquivos potencialmente maliciosos com limites de tamanho, tempo e memória e isolamento quando aplicável.
- Não registrar senhas, tokens ou conteúdo confidencial desnecessário nos logs.
- Não transmitir documentos ou metadados a serviços externos.
- Preservar originais e registrar a origem dos dados extraídos.
- Restringir e verificar backups, restaurações, exportações e exclusões.

## 6. Desenvolvimento, testes e distribuição

Cada versão deverá possuir número de versão, changelog, evidências de testes, relatório de homologação, instruções de instalação/atualização e hash SHA-256 do pacote.

A liberação exige:
- testes automatizados aplicáveis aprovados;
- build Windows concluído;
- instalação e smoke test em Windows compatível;
- validação de persistência, integridade e recuperação do catálogo;
- confirmação de funcionamento offline;
- registro de limitações e problemas conhecidos.

A aprovação de CI não substitui o teste em equipamento Windows equivalente ao ambiente de uso da EGT.

## 7. Situação

Este documento atualiza a direção de produto e os limites de escopo. Não afirma que todos os itens estejam implementados ou homologados. O status real de cada função deve continuar sendo informado no README, roadmap e relatórios de teste.
