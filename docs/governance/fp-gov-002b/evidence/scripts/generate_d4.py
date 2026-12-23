#!/usr/bin/env python3
"""Gera o protótipo D4 — Unified Workspace (18 estados), isolado e fictício.

Saída: evidence/preview/d4.html
Nenhuma chamada externa, nenhum dado real, nenhum executor.
"""
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "preview" / "d4.html"

STATES = [
    ("welcome", "Boas-vindas"),
    ("workspace", "Seleção de workspace"),
    ("empty", "Workspace vazio"),
    ("scan", "Scan em andamento"),
    ("scan-result", "Resultado do scan"),
    ("dirs", "Navegação por diretórios"),
    ("table", "Visualização tabular"),
    ("rules", "Editor de regras"),
    ("rule-invalid", "Regra inválida"),
    ("preview", "Prévia de reorganização"),
    ("diff", "Antes e depois"),
    ("explain", "Explicação de operação"),
    ("conflict", "Conflito de nomes"),
    ("blocked", "Operação bloqueada"),
    ("history", "Histórico experimental"),
    ("settings", "Configurações"),
    ("error", "Estado de erro"),
    ("recovery", "Recuperação experimental"),
]

CSS = """
:root{--bg:#0f1418;--panel:#151c21;--panel2:#1c262c;--ink:#e9eef2;--muted:#a9b6bf;--line:#2a3740;--acc:#e8b04b;--acc-ink:#241a05;--ok:#6fd3a6;--warn:#e8b04b;--danger:#ff8f7a;--info:#8bb8ff;--radius:8px}
*{box-sizing:border-box}
html{font-size:16px}
body{margin:0;background:var(--bg);color:var(--ink);font:15px/1.55 "Cantarell",system-ui,sans-serif}
h1,h2,h3,h4{line-height:1.25}
a{color:var(--info)}
:focus-visible{outline:2px solid var(--acc);outline-offset:2px}
.proto-head{display:flex;gap:1rem;justify-content:space-between;align-items:baseline;padding:12px 16px;border-bottom:1px solid var(--line);background:var(--panel)}
.proto-head h1{font-size:17px;margin:0;letter-spacing:.01em}
.proto-head .sub{color:var(--muted);font-weight:400}
.proto-head p{margin:0;font-size:13px;color:var(--muted)}
.state-nav{display:flex;flex-wrap:wrap;gap:6px;padding:10px 16px;border-bottom:1px solid var(--line);background:var(--panel)}
.state-nav button{font:inherit;font-size:13px;border:1px solid var(--line);background:transparent;color:var(--ink);border-radius:5px;padding:4px 8px;cursor:pointer;min-height:28px}
.state-nav button[aria-pressed=true]{background:var(--acc);color:var(--acc-ink);border-color:var(--acc);font-weight:600}
.status-line{padding:6px 16px;color:var(--muted);font-size:13px;margin:0}
.app{display:grid;grid-template-columns:220px minmax(0,1fr) 300px;gap:12px;padding:12px;align-items:start}
.app.two{grid-template-columns:220px minmax(0,1fr)}
.panel{background:var(--panel);border:1px solid var(--line);border-radius:var(--radius);padding:14px;min-width:0}
.panel h2{font-size:13px;margin:0 0 8px;color:var(--muted);font-weight:600;letter-spacing:.02em}
.panel h3{margin:0 0 4px;font-size:18px}
.lead{color:var(--muted);font-size:15px;margin:2px 0 12px}
ul.tree{list-style:none;margin:0;padding:0;font-size:14px}
ul.tree ul{list-style:none;padding-left:14px}
ul.tree li{padding:2px 0}
ul.tree .sel{color:var(--acc);font-weight:600}
.tbl{width:100%;border-collapse:collapse;font-size:13.5px}
.tbl caption{text-align:left;color:var(--muted);font-size:12.5px;padding-bottom:6px}
.tbl th,.tbl td{text-align:left;padding:6px 8px;border-bottom:1px solid var(--line);vertical-align:top}
.tbl thead th{font-size:12.5px;color:var(--muted);font-weight:600}
.tbl tbody tr:hover{background:var(--panel2)}
.badge{display:inline-block;font-size:12.5px;font-weight:600;padding:1px 8px;border-radius:999px;border:1px solid var(--line);white-space:nowrap}
.badge.ok{color:var(--ok);border-color:var(--ok)}
.badge.warn{color:var(--warn);border-color:var(--warn)}
.badge.danger{color:var(--danger);border-color:var(--danger)}
.badge.info{color:var(--info);border-color:var(--info)}
.badge.muted{color:var(--muted)}
.mono{font-family:"JetBrains Mono","Noto Sans Mono",monospace;font-size:13px}
.note{border-left:3px solid var(--info);background:var(--panel2);padding:8px 10px;border-radius:4px;font-size:14px;margin:10px 0}
.note.warn{border-color:var(--warn)}
.note.danger{border-color:var(--danger)}
.note.ok{border-color:var(--ok)}
.actions{display:flex;gap:8px;flex-wrap:wrap;margin-top:12px}
button.primary,button.secondary,button.quiet{font:inherit;font-size:14px;border-radius:6px;padding:6px 12px;cursor:pointer;min-height:32px}
button.primary{background:var(--acc);color:var(--acc-ink);border:1px solid var(--acc);font-weight:600}
button.secondary{background:transparent;color:var(--ink);border:1px solid var(--line)}
button.quiet{background:transparent;color:var(--muted);border:1px dashed var(--line)}
button:disabled{opacity:.55;cursor:not-allowed}
.inspector dl{display:grid;grid-template-columns:96px 1fr;gap:4px 8px;margin:0;font-size:14px}
.inspector dt{color:var(--muted)}
.inspector dd{margin:0;overflow-wrap:anywhere}
.guided{max-width:760px;margin:20px auto}
.card{background:var(--panel);border:1px solid var(--line);border-radius:14px;padding:22px}
.card h3{font-size:22px;margin:0 0 4px}
.step{color:var(--muted);font-size:13px;letter-spacing:.04em;margin-bottom:8px}
.rowcard{display:flex;gap:12px;justify-content:space-between;align-items:center;border:1px solid var(--line);border-radius:10px;padding:10px 12px;margin:8px 0;background:var(--bg)}
.rowcard .name{font-weight:600;overflow-wrap:anywhere}
.kv{display:grid;grid-template-columns:120px 1fr;gap:6px 12px;font-size:14px}
.kv dt{color:var(--muted)}
.kv dd{margin:0}
.timeline{list-style:none;margin:0;padding:0}
.timeline li{border-left:2px solid var(--line);padding:2px 0 10px 12px;margin-left:4px;font-size:14px}
.timeline li .when{color:var(--muted);font-size:12.5px}
.bar{height:8px;background:var(--panel2);border-radius:999px;overflow:hidden;margin:8px 0}
.bar span{display:block;height:100%;background:var(--acc)}
.grid2{display:grid;grid-template-columns:1fr 1fr;gap:12px}
.pill-row{display:flex;gap:6px;flex-wrap:wrap;align-items:center}
fieldset{border:1px solid var(--line);border-radius:8px;margin:0 0 12px;padding:12px}
legend{padding:0 6px;color:var(--muted);font-size:14px}
label{font-size:14px}
input,select{font:inherit;font-size:14px;background:var(--bg);color:var(--ink);border:1px solid var(--line);border-radius:5px;padding:5px 8px;min-height:30px}
.field{display:grid;gap:4px;margin:8px 0}
.check{display:flex;gap:8px;align-items:flex-start;margin:6px 0}
.check input{margin-top:4px}
.small{font-size:13px;color:var(--muted)}
.visually-hidden{position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap;border:0}
@media(max-width:1000px){.app{grid-template-columns:1fr}.rail,.inspector{order:3}}
@media(prefers-reduced-motion:reduce){*{transition:none!important;animation:none!important}}
@media(prefers-contrast:more){:root{--muted:#d3dde3;--line:#5a6b76}}
"""

JS = """
const buttons=[...document.querySelectorAll('.state-nav button')];
const panels=[...document.querySelectorAll('[data-panel]')];
const status=document.getElementById('state-status');
function show(id){
  panels.forEach(p=>{p.hidden=p.dataset.panel!==id});
  buttons.forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.state===id)));
  const label=buttons.find(b=>b.dataset.state===id)?.textContent||id;
  status.textContent='Exibindo: '+label+'.';
}
buttons.forEach(b=>b.addEventListener('click',()=>show(b.dataset.state)));
show('welcome');
document.addEventListener('keydown',e=>{
  if(e.target.closest('input,select,textarea')) return;
  const i=buttons.findIndex(b=>b.getAttribute('aria-pressed')==='true');
  if(e.key==='ArrowRight'){buttons[(i+1)%buttons.length].click();buttons[(i+1)%buttons.length].focus();}
  if(e.key==='ArrowLeft'){buttons[(i-1+buttons.length)%buttons.length].click();buttons[(i-1+buttons.length)%buttons.length].focus();}
});
"""

ROW_FILES = [
    ("contrato_cliente_a.pdf", "482 KB", "Contratos", "extensão .pdf + nome", "baixo", "pronto"),
    ("nota_fiscal_2026-12.pdf", "91 KB", "Notas fiscais", "nome contém nota_fiscal", "baixo", "pronto"),
    ("logo-final.png", "2,2 MB", "Design/Logos", "extensão .png", "médio", "conflito"),
    ("IMG_0421.jpg", "4,9 MB", "Fotos/2026", "data EXIF simulada", "baixo", "pronto"),
    ("relatorio_v3.docx", "33 KB", "Relatórios", "extensão .docx", "baixo", "pronto"),
    ("projeto.psd", "18 MB", "Projetos", "extensão .psd", "médio", "duplicado"),
    ("backup_antigo.tar.gz", "512 MB", "Arquivos", "sem regra", "alto", "bloqueado"),
]


def badge(kind: str, text: str) -> str:
    return f'<span class="badge {kind}">{text}</span>'


def shell(state: str, main: str, inspector: str | None = None, two: bool = False) -> str:
    insp = f'<aside class="panel inspector" aria-label="Inspetor">{inspector}</aside>' if inspector else ""
    cls = "app two" if two or not inspector else "app"
    return f"""
<div data-panel="{state}" hidden>
  <div class="{cls}">
    <nav class="panel rail" aria-label="Pastas">
      <h2>Raízes autorizadas</h2>
      <ul class="tree"><li class="sel">Downloads</li><li>Documentos<ul><li>Financeiro</li><li>Jurídico</li></ul></li><li>Projetos</li><li>Fotos</li></ul>
      <h2 style="margin-top:12px">Filtros</h2>
      <div class="pill-row"><button class="secondary" type="button">Todos</button><button class="quiet" type="button">Conflitos</button><button class="quiet" type="button">Bloqueados</button></div>
    </nav>
    <main class="panel" aria-label="Conteúdo">{main}</main>
    {insp}
  </div>
</div>"""


def table(rows: list[tuple[str, str]], caption: str, headers: list[str], extra: str = "") -> str:
    head = "".join(f'<th scope="col">{h}</th>' for h in headers)
    body = "".join(rows)
    return f'<table class="tbl"><caption>{caption}</caption><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table>{extra}'


def file_rows(items=ROW_FILES) -> list[tuple[str, str]]:
    out = []
    for name, size, dest, reason, risk, status in items:
        status_map = {
            "pronto": ("ok", "pronto"),
            "conflito": ("warn", "conflito"),
            "bloqueado": ("danger", "bloqueado"),
            "duplicado": ("info", "duplicado"),
            "inválido": ("danger", "inválido"),
        }
        kind, label = status_map[status]
        out.append(
            f"<tr><td>{name}</td><td>{dest}</td><td>{reason}</td><td>{risk}</td>"
            f"<td>{badge(kind, label)}</td></tr>"
        )
    return out


P = {}

P["welcome"] = f"""
<div class="guided"><div class="card">
  <p class="step">Passo 1 de 3 · orientação</p>
  <h3>Boas-vindas ao FilePilot</h3>
  <p class="lead">Você organiza arquivos com prévia e histórico. Nada é alterado sem a sua revisão.</p>
  <div class="note ok">Nenhuma pasta foi acessada ainda. Nada foi alterado.</div>
  <div class="rowcard"><span class="name">1. Escolher uma pasta autorizada</span>{badge('muted', 'próximo')}</div>
  <div class="rowcard"><span class="name">2. Criar regras e revisar a prévia</span>{badge('muted', 'depois')}</div>
  <div class="rowcard"><span class="name">3. Acompanhar o histórico</span>{badge('muted', 'depois')}</div>
  <div class="actions"><button class="primary" type="button">Começar</button><button class="secondary" type="button">Agora não</button></div>
</div></div>"""

P["workspace"] = f"""
<div class="guided"><div class="card">
  <p class="step">Passo 2 de 3 · workspace</p>
  <h3>Escolha a pasta de trabalho</h3>
  <p class="lead">Somente pastas autorizadas por você serão lidas. Você pode remover a autorização depois.</p>
  {table(
    [f"<tr><td>Downloads</td><td>3.812 itens</td><td>{badge('ok','local')}</td></tr>",
     f"<tr><td>Documentos</td><td>18.204 itens</td><td>{badge('ok','local')}</td></tr>",
     f"<tr><td>Projetos</td><td>1.240 itens</td><td>{badge('ok','local')}</td></tr>"],
    "Pastas candidatas (dados fictícios)",
    ["Pasta", "Itens", "Volume"])}
  <div class="note">Um volume de rede ou removível apareceria como <strong>bloqueado</strong> até confirmação explícita.</div>
  <div class="actions"><button class="primary" type="button">Usar Downloads</button><button class="secondary" type="button">Escolher outra pasta</button></div>
</div></div>"""

P["empty"] = f"""
<div class="guided"><div class="card">
  <p class="step">Passo 3 de 3 · workspace vazio</p>
  <h3>Nenhum arquivo encontrado ainda</h3>
  <p class="lead">Esta pasta ainda não foi lida nesta sessão. Você pode iniciar uma varredura somente leitura.</p>
  <div class="note">A varredura não move, apaga ou renomeia nada. Ela apenas inventaria nomes, tamanhos e tipos.</div>
  <div class="actions"><button class="primary" type="button">Iniciar varredura</button><button class="secondary" type="button">Escolher outra pasta</button></div>
</div></div>"""

P["scan"] = f"""
<h3>Varredura em andamento</h3>
<p class="lead">Lendo Downloads · somente leitura · você pode cancelar.</p>
<div class="bar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="26" aria-label="Progresso da varredura"><span style="width:26%"></span></div>
<p class="small">12.480 de ~48.000 itens estimados · 7 pastas ocultas excluídas · 2 diretórios sem permissão</p>
{table(
  [f"<tr><td>ler diretório</td><td>Downloads/Fotos</td><td>{badge('ok','ok')}</td></tr>",
   f"<tr><td>ler diretório</td><td>Downloads/Privado</td><td>{badge('warn','permissão negada')}</td></tr>",
   f"<tr><td>classificar</td><td>12.480 itens</td><td>{badge('ok','em andamento')}</td></tr>"],
  "Registro da varredura",
  ["Etapa", "Alvo", "Estado"])}
<div class="actions"><button class="secondary" type="button">Cancelar varredura</button></div>"""

P["scan-result"] = f"""
<h3>Resultado da varredura</h3>
<p class="lead">Downloads · 48.213 itens · 2 diretórios sem permissão · concluída em 2,1 s (simulado).</p>
<div class="pill-row"><span>arquivos 47.102</span><span>·</span><span>pastas 1.111</span><span>·</span><span>{badge('warn','2 sem permissão')}</span><span>{badge('muted','nada alterado')}</span></div>
{table(
  [f"<tr><td>PDF</td><td>8.120</td><td>1,2 GB</td><td>{badge('ok','regra Notas fiscais')}</td></tr>",
   f"<tr><td>JPG/PNG</td><td>20.480</td><td>14,8 GB</td><td>{badge('ok','regra Fotos')}</td></tr>",
   f"<tr><td>PSD</td><td>812</td><td>9,1 GB</td><td>{badge('warn','sem regra')}</td></tr>",
   f"<tr><td>outros</td><td>17.690</td><td>6,3 GB</td><td>{badge('muted','sem regra')}</td></tr>"],
  "Tipos detectados pelo objeto real, não pela extensão",
  ["Tipo", "Itens", "Tamanho", "Regra aplicável"])}
<div class="actions"><button class="primary" type="button">Revisar regras</button><button class="secondary" type="button">Ver tabela completa</button></div>"""

DIR_ROWS = [
    '<tr><td><a href="#">2025</a></td><td>3.980</td><td>8,2 GB</td></tr>',
    '<tr><td><a href="#">2026</a></td><td>4.120</td><td>9,4 GB</td></tr>',
    '<tr><td><a href="#">originais</a></td><td>640</td><td>12,1 GB</td></tr>',
]

P["dirs"] = f"""
<h3>Navegação por diretórios</h3>
<p class="lead">Downloads / Fotos / 2026 · 4.120 itens · breadcrumb ancorado em raiz autorizada.</p>
{table(
  DIR_ROWS,
  "Subdiretórios de Fotos",
  ["Pasta", "Itens", "Tamanho"])}
<div class="note">Nenhum symlink é seguido. Um link para fora da raiz aparece como <strong>fora da raiz</strong> e não é aberto.</div>"""

P["table"] = f"""
<h3>Visualização tabular</h3>
<p class="lead">Compare item, destino, regra e motivo. Selecione com Espaço; estenda com Shift+seta.</p>
{table(file_rows(), "Prévia do plano · dados fictícios", ["Item", "Destino", "Regra", "Risco", "Estado"], '<div class="note">Risco é uma classificação conservadora, não uma probabilidade calculada.</div>')}
<div class="actions"><button class="primary" type="button">Revisar seleção</button><button class="secondary" type="button">Exportar prévia (fictício)</button></div>"""

P["rules"] = f"""
<h3>Editor de regras</h3>
<p class="lead">Regras são dados declarativos. Nenhuma condição executa código.</p>
<div class="grid2">
<div>
<fieldset><legend>Condições</legend>
  <div class="field"><label for="r-ext">Extensão</label><input id="r-ext" value="pdf"></div>
  <div class="field"><label for="r-name">Nome contém</label><input id="r-name" value="nota_fiscal"></div>
  <div class="field"><label for="r-size">Tamanho mínimo (KB)</label><input id="r-size" value="1"></div>
</fieldset>
<fieldset><legend>Ação</legend>
  <div class="field"><label for="r-dest">Mover para</label><input id="r-dest" value="Documentos/Notas fiscais"></div>
</fieldset>
</div>
<div>
{table(
  [f"<tr><td>Notas fiscais</td><td>prioridade 20</td><td>{badge('ok','ativa')}</td></tr>",
   f"<tr><td>Contratos</td><td>prioridade 10</td><td>{badge('ok','ativa')}</td></tr>",
   f"<tr><td>Fotos</td><td>prioridade 10</td><td>{badge('warn','conflito potencial')}</td></tr>"],
  "Regras existentes",
  ["Regra", "Prioridade", "Estado"])}
</div></div>
<div class="actions"><button class="primary" type="button">Validar regra</button><button class="secondary" type="button">Descartar</button></div>"""

P["rule-invalid"] = f"""
<h3>Regra inválida</h3>
<p class="lead">A regra não foi salva. Nada foi alterado.</p>
<div class="note danger"><strong>Destino inválido:</strong> “../../fora” contém travessia com “..”. Use um caminho relativo dentro da raiz autorizada, como “Documentos/Notas fiscais”.</div>
<fieldset><legend>Corrigir regra</legend>
  <div class="field"><label for="ri-dest">Mover para</label><input id="ri-dest" aria-invalid="true" aria-describedby="ri-err" value="../../fora"><p id="ri-err" class="small" style="color:var(--danger)">Caminho deve ser relativo e sem “..”.</p></div>
</fieldset>
<div class="actions"><button class="primary" type="button">Tentar novamente</button><button class="secondary" type="button">Remover regra</button></div>"""

P["preview"] = f"""
<h3>Prévia de reorganização</h3>
<p class="lead">24 itens · 21 prontos · 2 conflitos · 1 bloqueado. Nada foi movido.</p>
<div class="pill-row"><button class="secondary" type="button">Todos</button><button class="quiet" type="button">Somente conflitos</button><button class="quiet" type="button">Somente bloqueados</button></div>
{table(file_rows()[:6], "Prévia por item com explicação", ["Item", "Destino", "Regra", "Risco", "Estado"], '<div class="note warn">2 itens exigem decisão; 1 item está bloqueado por volume desconhecido.</div>')}
<div class="actions"><button class="primary" type="button" disabled>Executar (bloqueado no MVP)</button><button class="secondary" type="button">Voltar às regras</button></div>"""

P["diff"] = f"""
<h3>Antes e depois</h3>
<p class="lead">Comparação lado a lado. O “depois” é uma simulação, não um efeito.</p>
{table(
  [f"<tr><td class='mono'>Downloads/nota_fiscal_2026-12.pdf</td><td>→</td><td class='mono'>Documentos/Notas fiscais/nota_fiscal_2026-12.pdf</td></tr>",
   f"<tr><td class='mono'>Downloads/IMG_0421.jpg</td><td>→</td><td class='mono'>Fotos/2026/IMG_0421.jpg</td></tr>",
   f"<tr><td class='mono'>Downloads/logo-final.png</td><td>✕</td><td class='mono'>Design/Logos/logo-final.png (destino ocupado)</td></tr>"],
  "Antes → depois (simulado)",
  ["Antes", "", "Depois"])}
<div class="note">Itens com ✕ não serão movidos até que o conflito seja resolvido.</div>"""

P["explain"] = f"""
<h3>Explicação da operação #42</h3>
<p class="lead">nota_fiscal_2026-12.pdf → Documentos/Notas fiscais/</p>
<table class="tbl"><caption>Como a decisão foi tomada</caption>
<thead><tr><th scope="col">Fator</th><th scope="col">Observado</th><th scope="col">Efeito</th></tr></thead>
<tbody>
<tr><td>Regra vencedora</td><td>Notas fiscais (prioridade 20)</td><td>destino escolhido</td></tr>
<tr><td>Condições</td><td>extensão .pdf · nome contém nota_fiscal</td><td>casou</td></tr>
<tr><td>Outras candidatas</td><td>Contratos (10), Fotos (10)</td><td>não casaram</td></tr>
<tr><td>Conflito de destino</td><td>ausente</td><td>sem bloqueio</td></tr>
<tr><td>Identidade</td><td>dev 57 · ino 9182 · 91 KB</td><td>objeto verificado</td></tr>
</tbody></table>
<div class="note ok">Journal: op #42 em PREPARED antes de qualquer efeito; nenhum rename entre sistemas de arquivos.</div>
<div class="actions"><button class="secondary" type="button">Ver eventos do journal</button></div>"""

P["conflict"] = f"""
<h3>Conflito de nomes</h3>
<p class="lead">O destino já existe. Nada foi sobrescrito.</p>
<div class="grid2">
  <div class="rowcard"><div><div class="name">Origem</div><div class="small mono">logo-final.png · 2,2 MB · <span style="white-space:nowrap">2026-12-10</span></div></div>{badge('muted','a mover')}</div>
  <div class="rowcard"><div><div class="name">Destino existente</div><div class="small mono">logo-final.png · 1,9 MB · <span style="white-space:nowrap">2026-06-02</span></div></div>{badge('warn','preservado')}</div>
</div>
<table class="tbl"><caption>Opções e efeito exato de cada uma</caption>
<thead><tr><th scope="col">Opção</th><th scope="col">Resultado</th></tr></thead>
<tbody>
<tr><td><button class="primary" type="button">Manter ambos</button></td><td class="mono">logo-final (1).png + logo-final.png (original intacto)</td></tr>
<tr><td><button class="secondary" type="button">Pular este arquivo</button></td><td>origem permanece em Downloads; destino intacto</td></tr>
<tr><td><button class="secondary" type="button">Escolher outro destino</button></td><td>abre seletor dentro da raiz autorizada</td></tr>
</tbody></table>
<div class="note danger">Substituir não existe no MVP. Nenhuma opção apaga o destino.</div>"""

P["blocked"] = f"""
<h3>Operação bloqueada por segurança</h3>
<p class="lead">backup_antigo.tar.gz → Arquivos/backup_antigo.tar.gz</p>
<div class="note danger"><strong>Motivo:</strong> o volume de destino foi classificado como desconhecido (possível rede/FUSE). Operações nesses volumes são bloqueadas por padrão.</div>
<dl class="kv">
  <dt>O que aconteceu</dt><dd>nada foi movido, nada foi apagado</dd>
  <dt>Volume</dt><dd class="mono">fuse.sshfs · montagem remota</dd>
  <dt>Política</dt><dd>bloqueado sem confirmação explícita (não há botão de contorno neste protótipo)</dd>
  <dt>Próximo passo</dt><dd>escolher destino local ou encerrar a sessão</dd>
</dl>
<div class="actions"><button class="secondary" type="button">Ver por quê</button><button class="secondary" type="button">Remover item da seleção</button></div>"""

P["history"] = f"""
<h3>Histórico experimental</h3>
<p class="lead">Sessões registradas no journal. Nenhum item é apagado automaticamente.</p>
<table class="tbl"><caption>Sessões (simuladas)</caption>
<thead><tr><th scope="col">Sessão</th><th scope="col">Quando</th><th scope="col">Itens</th><th scope="col">Estado</th></tr></thead>
<tbody>
<tr><td class="mono">move-7f3a</td><td>hoje 14:02</td><td>24</td><td>{badge('ok','commitada')}</td></tr>
<tr><td class="mono">move-91bc</td><td>hoje 13:40</td><td>8</td><td>{badge('warn','recuperação necessária')}</td></tr>
<tr><td class="mono">undo-2d10</td><td>ontem 18:11</td><td>3</td><td>{badge('ok','desfeita verificada')}</td></tr>
</tbody></table>
<h2 style="margin-top:14px">Trilha da sessão move-91bc</h2>
<ul class="timeline">
<li><span class="when">13:40:02</span> PREPARED · intenção durável gravada</li>
<li><span class="when">13:40:02</span> EXECUTING · rename iniciado</li>
<li><span class="when">13:40:03</span> RECOVERY_REQUIRED · destino diverge do planejado</li>
<li><span class="when">13:41:10</span> decisão humana pendente</li>
</ul>"""

P["settings"] = f"""
<h3>Configurações</h3>
<p class="lead">Preferências locais. Nenhuma telemetria, nenhuma conta.</p>
<fieldset><legend>Geral</legend>
  <div class="field"><label for="s-lang">Idioma</label><select id="s-lang"><option>pt-BR</option><option>en</option></select></div>
  <div class="check"><input id="s-confirm" type="checkbox" checked><label for="s-confirm">Confirmar antes de qualquer operação</label></div>
</fieldset>
<fieldset><legend>Segurança</legend>
  <div class="check"><input id="s-cross" type="checkbox" disabled><label for="s-cross">Permitir entre sistemas de arquivos (indisponível no MVP)</label></div>
  <div class="check"><input id="s-auto" type="checkbox" disabled><label for="s-auto">Automação em segundo plano (indisponível no MVP)</label></div>
  <p class="small">Opções desabilitadas fazem parte do escopo bloqueado, não são bugs de UI.</p>
</fieldset>
<fieldset><legend>Aparência</legend>
  <div class="check"><input id="s-reduce" type="checkbox"><label for="s-reduce">Reduzir movimento</label></div>
  <div class="check"><input id="s-contrast" type="checkbox"><label for="s-contrast">Alto contraste</label></div>
</fieldset>
<div class="actions"><button class="primary" type="button">Salvar</button><button class="secondary" type="button">Restaurar padrões</button></div>"""

P["error"] = f"""
<h3>Estado de erro</h3>
<p class="lead">Não foi possível ler “Downloads/Privado”.</p>
<div class="note danger"><strong>Causa:</strong> permissão negada (EACCES) ao abrir o diretório. <br><strong>O que foi preservado:</strong> nenhum arquivo foi alterado; a varredura continuou nos demais diretórios. <br><strong>Próximo passo:</strong> ajustar a permissão da pasta ou adicioná-la às exclusões e tentar de novo.</div>
<table class="tbl"><caption>Detalhes técnicos copiáveis</caption>
<thead><tr><th scope="col">Campo</th><th scope="col">Valor</th></tr></thead>
<tbody>
<tr><td>operação</td><td class="mono">scan · sessão local</td></tr>
<tr><td>caminho</td><td class="mono">Downloads/Privado</td></tr>
<tr><td>erro</td><td class="mono">EACCES (13)</td></tr>
<tr><td>itens preservados</td><td>12.480 já inventariados</td></tr>
</tbody></table>
<div class="actions"><button class="primary" type="button">Tentar de novo</button><button class="secondary" type="button">Excluir esta pasta</button><button class="secondary" type="button">Copiar detalhes</button></div>"""

P["recovery"] = f"""
<h3>Recuperação experimental</h3>
<p class="lead">A operação #43 ficou indeterminada. Nada será apagado automaticamente.</p>
<table class="tbl"><caption>Evidência observada agora</caption>
<thead><tr><th scope="col">Ponta</th><th scope="col">Observação</th></tr></thead>
<tbody>
<tr><td>Origem</td><td class="mono">ausente</td></tr>
<tr><td>Destino</td><td class="mono">presente · tamanho 91 KB · hash b3:9f2a…</td></tr>
<tr><td>Esperado</td><td class="mono">hash b3:9f2a… · 91 KB</td></tr>
</tbody></table>
<div class="note warn">O destino confere com o conteúdo planejado e a origem está ausente: isso <strong>sugere</strong> COMMITTED. A decisão é registrada e auditável; uma segunda passada não altera o que já foi decidido.</div>
<div class="actions"><button class="primary" type="button">Registrar COMMITTED com evidência</button><button class="secondary" type="button">Manter em recuperação</button><button class="secondary" type="button">Abrir ambos os caminhos</button></div>
<div class="note">Se origem e destino existirem, ou se ambos estiverem ausentes, a operação permanece <strong>RECOVERY_REQUIRED</strong> e nenhuma cópia é removida.</div>"""


def inspector_for(state: str) -> str | None:
    if state in {"welcome", "workspace", "empty", "scan", "settings", "error", "blocked"}:
        return None
    if state == "history" or state == "recovery":
        return """
<h2>Trilha</h2>
<ol class="timeline"><li>Raízes autorizadas</li><li>Inventário</li><li>Prévia</li><li>Revisão</li><li>Execução bloqueada no MVP</li><li>Recuperação</li></ol>
<h2 style="margin-top:12px">Estado</h2><p class="small">protótipo · nenhuma execução real</p>"""
    if state == "conflict":
        return """
<h2>Inspetor</h2>
<dl><dt>Item</dt><dd>logo-final.png</dd><dt>Identidade</dt><dd class="mono">dev 57 · ino 9182</dd><dt>Conteúdo</dt><dd class="mono">b3:7c1e…</dd><dt>Risco</dt><dd>médio (destino ocupado)</dd><dt>Ação</dt><dd>nenhuma aplicada</dd></dl>"""
    return """
<h2>Inspetor</h2>
<dl><dt>Estado</dt><dd>prévia</dd><dt>Modo</dt><dd>protótipo descartável</dd><dt>Dados</dt><dd>fictícios</dd><dt>Nada alterado</dt><dd>sim</dd></dl>
<h2 style="margin-top:12px">Atalhos</h2><p class="small">J/K navegar · Espaço marcar · Esc fechar</p>"""


def build() -> str:
    nav = "".join(
        f'<button type="button" data-state="{sid}" aria-pressed="false">{i+1} · {label}</button>'
        for i, (sid, label) in enumerate(STATES)
    )
    panels = "".join(
        shell(sid, P[sid], inspector_for(sid), two=(inspector_for(sid) is None))
        for sid, _ in STATES
    )
    return f"""<!doctype html>
<html lang="pt-BR">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>D4 · Unified Workspace · FilePilot (protótipo)</title>
<style>{CSS}</style></head>
<body>
<header class="proto-head"><h1>FilePilot <span class="sub">· D4 · Unified Workspace</span></h1>
<p>Dados fictícios · nenhuma execução real · não homologado</p></header>
<nav class="state-nav" aria-label="Estados do protótipo">{nav}</nav>
<p id="state-status" role="status" class="status-line">Exibindo: Boas-vindas.</p>
<main>{panels}</main>
<script>{JS}</script>
</body></html>
"""


if __name__ == "__main__":
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(build(), encoding="utf-8")
    print(f"escrito: {OUT}")
