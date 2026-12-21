# Telemetria — template-auy

O crate público não depende de runtime de telemetria e não emite spans, métricas ou logs. Essa é
uma decisão de `no_std + alloc` e da regra dura 13 do workspace: instrumentação de runtime não
entra no caminho de renderização.

O adaptador HTTP/composition root do consumidor pode medir:

- tempo de resolução de dados e de renderização;
- quantidade de bytes canônicos e status de cache (`CachePlan`/`ETag`);
- taxa de `PartialResponse` e eventos de agente;
- erros de validação do template (que já falham em compilação).

Nenhum dado de request, sessão, segredo ou PII deve ser anexado ao template; o compilador não lê
ambiente nem I/O. O relatório de `repo verify` inclui apenas tempos de gate em milissegundos e
não registra valores sensíveis.
