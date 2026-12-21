# Padrão Tecnológico de Referência EGT
**Documento:** EGT-STD-001  
**Versão:** 0.1.0 — proposta controlada  
**Status:** Em avaliação; não autoriza migração automática nem substitui decisões específicas de cada produto.  
**Escopo:** aplicações desktop e ferramentas internas de engenharia e gestão documental.

## 1. Objetivo

Estabelecer uma arquitetura tecnológica coerente entre os projetos EGT, aproveitando as capacidades de cada tecnologia sem multiplicar linguagens, runtimes ou formas de distribuição sem necessidade. O padrão prioriza desempenho comprovado, confiabilidade, segurança, facilidade de manutenção, compatibilidade com o parque computacional existente e operação local/offline.

Este documento é uma linha de base para revisão. A escolha definitiva entre C# e Rust para motores de processamento intensivo permanece condicionada ao benchmark descrito em `docs/benchmark/ENGINE_BENCHMARK_CS_VS_RUST.md` (quando incorporado ao projeto de benchmark).

## 2. Princípios arquiteturais

1. **Local-first e offline-capable:** o sistema deve continuar útil sem internet, salvo função explicitamente dependente de serviço externo.
2. **Dados sob controle da EGT:** não enviar documentos, desenhos, planilhas ou dados de engenharia para nuvem sem aprovação formal.
3. **Responsabilidade única por camada:** cada tecnologia deve ter uma função definida e interfaces documentadas.
4. **Menor complexidade suficiente:** não adicionar uma linguagem, serviço ou processo separado sem benefício demonstrável.
5. **Compatibilidade como requisito:** desempenho em computador moderno não compensa falha nos equipamentos-alvo.
6. **Integridade antes de velocidade:** importação, indexação, cálculo e persistência devem ser verificáveis, transacionais quando aplicável e recuperáveis.
7. **Observabilidade sem exposição de conteúdo:** registrar estados, métricas e erros úteis sem coletar dados sensíveis ou conteúdo de engenharia desnecessário.
8. **Evolução incremental:** preservar funcionalidades validadas; evitar reescritas amplas sem justificativa técnica e plano de migração.
9. **Interfaces estáveis:** comunicação entre camadas por contratos versionados, dados explícitos e testes de compatibilidade.
10. **Decisões registradas:** exceções e escolhas relevantes devem ter ADR (Architecture Decision Record), motivação, alternativas e consequências.

## 3. Arquitetura de referência

| Camada | Tecnologia de referência | Responsabilidade |
|---|---|---|
| Interface | React + TypeScript | UI, componentes, validação de apresentação e experiência do usuário |
| Host desktop | C# / .NET | ciclo de vida da aplicação, integração Windows, permissões, arquivos, processos, distribuição e ponte com a UI |
| Persistência local | SQLite | dados estruturados locais, transações, índices, consultas e migrações de schema |
| Processamento especializado | Python | OCR, automação, integração com bibliotecas científicas e parsers quando o ecossistema Python trouxer vantagem concreta |
| Núcleo de alto desempenho | C# ou Rust, a decidir por benchmark | varredura, hashing, transformação de grandes volumes e processamento intensivo |
| Diagnóstico transversal | Diagnostics | telemetria técnica local, trilhas de eventos, inspeção, supervisão e recuperação conforme capacidades efetivamente integradas |

A arquitetura não exige que todos os produtos usem todas as camadas. Produtos simples podem ser integralmente C# + SQLite ou usar outra composição aprovada por ADR. React só deve ser adotado quando a interface web embutida trouxer benefício real frente a uma UI nativa.

## 4. Regras por tecnologia

### 4.1 React + TypeScript
- Concentrar apresentação, estado de interface e validações de UX.
- Não acessar diretamente o banco de dados nem executar operações privilegiadas no sistema operacional.
- Comunicar-se com o host por contrato explícito e versionado.
- Manter tipos compartilhados, tratamento de erros e testes de componentes.
- Evitar lógica de domínio crítica duplicada na interface.

### 4.2 C# / .NET
- Ser o host desktop padrão para aplicações Windows quando compatível com os sistemas-alvo.
- Orquestrar ciclo de vida, configuração, armazenamento, processos auxiliares e comunicação com a UI.
- Implementar regras de negócio quando não houver motivo mensurável para outro motor.
- Preferir publicação simples e reproduzível; avaliar executável único, tamanho, inicialização, consumo de RAM e dependências.
- Não presumir suporte a versões antigas do Windows: cada produto deve declarar e testar sua matriz mínima de SO e runtime.

### 4.3 SQLite
- Ser a opção padrão para banco embarcado/local de aplicações individuais ou cenários com concorrência compatível com suas características.
- Usar migrações versionadas, transações, índices justificados, integridade referencial e cópias de segurança testadas.
- Definir política de concorrência, bloqueios, recuperação e backup.
- Não tratar SQLite como substituto automático de servidor central multiusuário. Se houver necessidade de escrita concorrente distribuída, avaliar arquitetura de serviço e banco servidor separadamente, respeitando a política de dados da EGT.

### 4.4 Python
- Ser utilizado para tarefas em que bibliotecas e produtividade ofereçam vantagem clara: OCR, extração, automação, protótipos científicos e parsers especializados.
- Preferir execução isolada por processo/worker quando isso melhorar estabilidade, isolamento ou compatibilidade.
- Definir protocolo, timeout, cancelamento, limites de memória, logs e tratamento de falhas.
- Evitar tornar o Python requisito de instalação para o usuário final; empacotar o componente quando necessário.
- Não usar Python automaticamente no caminho crítico de alto volume sem benchmark.

### 4.5 Rust
- Ser candidato, não escolha automática, para componentes nativos de alto desempenho, segurança de memória e processamento paralelo.
- Adotar somente quando o ganho medido justificar FFI, build, depuração, distribuição e manutenção adicionais.
- Expor ABI/API pequena, estável, versionada e documentada quando integrado ao host C#.
- Definir ownership de memória, códigos de erro, cancelamento, compatibilidade binária e testes de integração.
- Não duplicar regras de negócio em Rust e C# sem fronteira clara.

### 4.6 Diagnostics
- Ser componente transversal opcional, integrado por etapas e conforme maturidade de cada produto.
- Não registrar conteúdo de desenhos, planilhas, documentos, dados pessoais ou caminhos completos por padrão.
- Documentar eventos, versões de protocolo, limites, retenção e comportamento offline.
- Distinguir claramente capacidades estáveis, experimentais e ainda não integradas.
- Não assumir autenticação ou confidencialidade de protocolo experimental sem validação criptográfica formal.

## 5. Persistência, arquivos e dados de engenharia

- Separar banco de dados, arquivos originais e artefatos derivados.
- Preservar originais; qualquer transformação deve gerar artefato rastreável.
- Registrar origem, versão do parser, data de processamento, hash e estado de validação quando pertinente.
- Tornar importações repetíveis e idempotentes sempre que possível.
- Não declarar 100% de precisão sem conjunto de validação representativo, métricas e limites conhecidos.
- Para documentos grandes, usar processamento incremental, checkpoints, cancelamento e retomada.
- Backups devem ser verificados por restauração, não apenas pela existência do arquivo.

## 6. Segurança e operação

- Princípio do menor privilégio; evitar exigir instalação administrativa quando tecnicamente possível.
- Não depender de internet para funções essenciais locais.
- Proteger segredos e credenciais; nunca gravá-los em logs ou repositórios.
- Validar entradas, arquivos e formatos antes de processar.
- Definir limites de tamanho, tempo e memória para tarefas intensivas.
- Assinar e versionar binários quando o processo de distribuição da EGT permitir.
- Documentar atualização, rollback, recuperação e suporte.
- Nuvem, sincronização externa e telemetria remota exigem aprovação explícita da EGT.

## 7. Qualidade e engenharia de software

Cada repositório deve definir:
- testes unitários, integração e regressão para regras críticas;
- testes de importação com dados reais anonimizados ou controlados;
- lint, análise estática e CI reproduzível;
- contratos e schemas versionados;
- migrações de banco testadas em bases vazias e existentes;
- logs acionáveis, mensagens simples para usuários e diagnóstico técnico separado;
- critérios de release, changelog e procedimento de rollback.

## 8. Critérios para exceções

Uma tecnologia fora do padrão pode ser adotada quando um ADR demonstrar:
- requisito que a arquitetura-base não atende adequadamente;
- alternativas avaliadas;
- ganho ou redução de risco mensurável;
- custo de integração, suporte, distribuição e manutenção;
- compatibilidade com o hardware e sistemas operacionais-alvo;
- plano de testes, observabilidade e reversão.

## 9. Governança e estado das decisões

**Definido como direção de referência:** React + TypeScript para UI quando aplicável; C#/.NET como host desktop Windows quando compatível; SQLite como persistência local; Python para processamento especializado justificado; Diagnostics como capacidade transversal.

**Em avaliação:** C# versus Rust para motor de processamento intensivo; arquitetura híbrida; limites de desempenho que justificam componente nativo.

**Não aprovado por este documento:** migração em massa de repositórios, nuvem corporativa, banco servidor central, substituição de tecnologias já validadas ou mudança de escopo de qualquer produto.

Revisar este padrão após o benchmark e sempre que houver mudança relevante de hardware, sistemas operacionais, requisitos de segurança ou estratégia de distribuição.

## 10. Documentos relacionados
- Benchmark C# vs Rust: especificação a manter no projeto independente de benchmark.
- ADRs específicos de cada repositório.
- Matriz de compatibilidade por produto e versão.
