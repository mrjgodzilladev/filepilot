#!/usr/bin/env python3
"""Gera as três direções visuais da FP-GOV-002 com 18 estados cada.

Protótipos descartáveis: HTML estático, dados fictícios, nenhuma API de filesystem.
Saída: docs/governance/fp-gov-002/evidence/prototypes/preview/
"""
from __future__ import annotations

from html import escape
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "prototypes" / "preview"
OUT.mkdir(parents=True, exist_ok=True)

STATES = [
    ("welcome", "Boas-vindas", "O FilePilot organiza arquivos com prévia e histórico. Nada é alterado sem a sua revisão.", [], "Nenhuma pasta foi acessada ainda.", "Começar"),
    ("workspace", "Seleção de workspace", "Escolha as pastas autorizadas. O app só lê o que estiver aqui.", [("Download", "~/Downloads", "312 arquivos"), ("Documentos", "~/Documentos", "1.204 arquivos"), ("Projetos", "~/Projetos", "não autorizada"), ("HD externo", "/mnt/hd", "desconectado")], "O journal fica em disco local, fora das pastas sincronizadas.", "Continuar com 2 pastas"),
    ("empty", "Workspace vazio", "Nenhum arquivo encontrado nas raízes autorizadas.", [], "Verifique se a pasta certa foi escolhida ou adicione outra raiz.", "Adicionar pasta"),
    ("scan", "Scan em andamento", "Varredura somente leitura. Você pode cancelar sem consequência.", [("Metadados", "198 de 312", "em andamento"), ("Conteúdo", "0", "aguardando"), ("Erros", "0", "nenhum")], "Nada foi alterado. O inventário é uma fotografia.", "Cancelar varredura"),
    ("scan-result", "Resultado do scan", "312 arquivos em 14 pastas. Dois downloads parecem incompletos.", [("PDF", "212", "prontos"), ("Imagens", "41", "prontas"), ("Compactados", "33", "prontos"), ("Incompletos", "2", "serão ignorados")], "Arquivos em download ficam de fora por padrão.", "Criar regras"),
    ("dirs", "Navegação por diretórios", "Uma árvore comum, com foco e estado selecionado visíveis.", [("Downloads/2026", "198 arquivos", "selecionado"), ("Downloads/Pendentes", "2 arquivos", ""), ("Documentos/Financeiro", "84 arquivos", "")], "Pastas são expandidas sem sair da raiz autorizada.", "Abrir pasta"),
    ("table", "Visualização tabular", "Compare nome, tamanho, tipo, data e situação em uma tabela.", [("contrato_cliente_a.pdf", "482 KB", "pronto"), ("nota_fiscal_2026-12.pdf", "91 KB", "pronto"), ("logo-final.png", "2,2 MB", "conflito"), ("backup-old.tar.gz", "512 MB", "inválido")], "Seleção múltipla com teclado: Espaço marca, Shift+seta estende.", "Revisar seleção"),
    ("rules", "Editor de regras", "Regras são dados: condição, ação, destino e prioridade.", [("Notas fiscais", "6 condições", "prioridade 20"), ("Design", "4 condições", "prioridade 10"), ("Exports", "3 condições", "prioridade 10 · conflito")], "Empate de prioridade com destinos diferentes exige decisão humana.", "Salvar regra"),
    ("rule-invalid", "Regra inválida", "A regra não pode ser salva enquanto o destino for inválido.", [("Condição", "extensão = pdf", "válida"), ("Destino", "../fora", "rejeitado: travessia"), ("Prioridade", "abc", "rejeitado: número")], "Erros são explicados no campo, não em um toast genérico.", "Corrigir"),
    ("preview", "Prévia de reorganização", "12 itens: 9 prontos, 2 conflitos, 1 inválido. Nada foi alterado.", [("contrato_cliente_a.pdf", "Jurídico/", "pronto"), ("logo-final.png", "Marca/Logos/", "conflito"), ("backup-old.tar.gz", "Backups/", "inválido"), ("IMG_0421.jpg", "Fotos/2026/", "pronto")], "A prévia é somente leitura e não cria pastas.", "Revisar 9 prontos"),
    ("diff", "Comparação antes/depois", "Veja exatamente o que muda em cada arquivo.", [("nota_fiscal.pdf", "Downloads → Financeiro/2026", "mover"), ("logo.png", "Downloads → Logos/logo-2.png", "manter ambos"), ("contrato.pdf", "sem mudança", "pular")], "O destino existente é comparado por tamanho e hash quando disponível.", "Aplicar seleção"),
    ("explain", "Explicação de uma operação", "Por que este arquivo foi escolhido e o que acontecerá com ele.", [("Regra vencedora", "Notas fiscais (20)", ""), ("Outras que casaram", "PDFs (10)", ""), ("Destino", "Documentos/Financeiro/2026/", "não existe"), ("Recuperação", "desfazível se o destino não mudar", "")], "Toda linha do plano tem uma explicação legível.", "Entendi"),
    ("conflict", "Conflito de nomes", "O destino já existe. Nada foi sobrescrito.", [("Origem", "logo-final.png · 2,2 MB", "2026-12-10"), ("Destino", "logo-final.png · 1,9 MB", "2026-06-02")], "Opções: pular, manter ambos com sufixo, escolher outro destino. Substituir não existe no MVP.", "Manter ambos"),
    ("blocked", "Operação bloqueada por segurança", "O journal não pôde ser aberto. Movimentações estão bloqueadas.", [("Journal", "indisponível", "bloqueado"), ("Backup", "2026-12-22 12:00", "disponível"), ("Modo", "somente leitura", "")], "Nada será apagado automaticamente. A revisão é humana.", "Restaurar backup"),
    ("history", "Histórico experimental", "O que aconteceu, inclusive falhas e estados ambíguos.", [("14:02", "287 itens", "concluída"), ("13:40", "12 itens", "desfeita"), ("13:10", "8 itens", "1 falhou"), ("12:55", "3 itens", "requer revisão")], "O histórico não reescreve falha como sucesso.", "Ver sessão"),
    ("settings", "Configurações", "Idioma, aparência, acessibilidade e local do journal.", [("Idioma", "Português (Brasil)", "padrão"), ("Tema", "Automático", ""), ("Movimento", "Reduzir", "preferência"), ("Journal", "~/.local/share/filepilot", "local")], "O journal nunca deve ficar em pasta sincronizada.", "Salvar"),
    ("error", "Estado de erro", "Algo falhou e o estado real é mostrado, sem esconder nada.", [("Operação", "#42 mover relatorio.pdf", "falhou"), ("Motivo", "permissão negada", "EACCES"), ("Origem", "intacta", "verificada"), ("Destino", "não criado", "")], "Falha parcial nunca é apresentada como sucesso integral.", "Ver detalhes"),
    ("recovery", "Recuperação experimental", "Uma operação ficou no meio do caminho. As duas cópias existem e são idênticas.", [("Origem", "Downloads/relatorio.pdf", "presente · hash 4f2a"), ("Destino", "Documentos/Relatórios/relatorio.pdf", "presente · hash 4f2a"), ("Decisão", "manter as duas", "padrão seguro")], "Nenhuma cópia é apagada automaticamente. A decisão fica registrada.", "Registrar decisão"),
]

D1_CSS = """
:root{--bg:#0d1315;--panel:#141c1f;--panel2:#1b262a;--ink:#e6edf0;--muted:#9fb0b7;--line:#27353a;--acc:#4fd1c5;--acc-ink:#062a27;--warn:#ffc857;--danger:#ff8a8a;--ok:#7ee2a8;--radius:6px}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:14px/1.45 "Cantarell",system-ui,sans-serif}
.proto-head{display:flex;gap:1rem;justify-content:space-between;align-items:baseline;padding:.7rem 1rem;border-bottom:1px solid var(--line);background:var(--panel)}
.proto-head h1{font-size:.95rem;margin:0;letter-spacing:.03em}.proto-head .sub{color:var(--muted);font-weight:400}
.state-nav{display:flex;flex-wrap:wrap;gap:.3rem;padding:.5rem 1rem;border-bottom:1px solid var(--line);background:var(--panel)}
.state-nav button{font:inherit;font-size:.72rem;border:1px solid var(--line);background:transparent;color:var(--ink);border-radius:4px;padding:.2rem .45rem;cursor:pointer}
.state-nav button[aria-pressed=true]{background:var(--acc);color:var(--acc-ink);border-color:var(--acc)}
.app{display:grid;grid-template-columns:210px minmax(0,1fr) 280px;gap:.6rem;padding:.6rem;align-items:start}
.panel{background:var(--panel);border:1px solid var(--line);border-radius:var(--radius);padding:.6rem;min-width:0}
.panel h2{font-size:.8rem;margin:0 0 .4rem;text-transform:uppercase;letter-spacing:.08em;color:var(--muted)}
ul.tree{list-style:none;margin:0;padding:0;font-size:.82rem}ul.tree ul{list-style:none;padding-left:.8rem}ul.tree li{padding:.1rem 0}ul.tree .sel{color:var(--acc);font-weight:700}
.content h3{margin:0 0 .2rem;font-size:1rem}.content .lead{color:var(--muted);font-size:.84rem;margin:.1rem 0 .6rem}
.tbl{width:100%;border-collapse:collapse;font-size:.8rem}.tbl caption{text-align:left;color:var(--muted);font-size:.72rem;padding-bottom:.3rem}
.tbl th,.tbl td{text-align:left;padding:.28rem .35rem;border-bottom:1px solid var(--line)}.tbl thead th{font-size:.68rem;text-transform:uppercase;color:var(--muted);letter-spacing:.06em}
.mono{font-family:"JetBrains Mono","Noto Sans Mono",monospace;font-size:.78rem}
.note{border-left:3px solid var(--acc);background:var(--panel2);padding:.35rem .5rem;border-radius:4px;font-size:.78rem;margin-top:.5rem}
.note.warn{border-color:var(--warn)}.note.danger{border-color:var(--danger)}.note.ok{border-color:var(--ok)}
.badge{display:inline-block;font-size:.68rem;font-weight:700;padding:.02rem .35rem;border-radius:999px;border:1px solid var(--line)}
.badge.ok{color:var(--ok)}.badge.warn{color:var(--warn)}.badge.danger{color:var(--danger)}.badge.info{color:var(--acc)}
.actions{display:flex;gap:.4rem;flex-wrap:wrap;margin-top:.6rem}
button.primary,button.secondary{font:inherit;font-size:.78rem;border-radius:5px;padding:.25rem .55rem;cursor:pointer}
button.primary{background:var(--acc);color:var(--acc-ink);border:1px solid var(--acc)}button.secondary{background:transparent;color:var(--ink);border:1px solid var(--line)}
.inspector dl{display:grid;grid-template-columns:80px 1fr;gap:.2rem .4rem;margin:0;font-size:.76rem}.inspector dt{color:var(--muted)}.inspector dd{margin:0;overflow-wrap:anywhere}
.kbd{font-family:monospace;font-size:.72rem;border:1px solid var(--line);border-bottom-width:2px;border-radius:3px;padding:0 .25rem}
@media(max-width:900px){.app{grid-template-columns:1fr}}
"""

D2_CSS = """
:root{--bg:#faf7f1;--paper:#fffdf9;--ink:#22282c;--muted:#5e6a70;--line:#e0d8cb;--acc:#0f6f66;--acc-ink:#fff;--warn:#8a5a00;--warn-bg:#fff1cf;--danger:#9b2c2c;--danger-bg:#ffe9e5;--ok:#1c6b3c;--ok-bg:#e7f5ec;--radius:14px}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.55 "Cantarell",system-ui,sans-serif}
.proto-head{display:flex;gap:1rem;justify-content:space-between;align-items:baseline;padding:.9rem 1.2rem;border-bottom:1px solid var(--line);background:var(--paper)}
.proto-head h1{font-size:1rem;margin:0}.proto-head .sub{color:var(--muted);font-weight:400}
.state-nav{display:flex;flex-wrap:wrap;gap:.35rem;padding:.6rem 1.2rem;border-bottom:1px solid var(--line);background:var(--paper)}
.state-nav button{font:inherit;font-size:.75rem;border:1px solid var(--line);background:transparent;color:var(--ink);border-radius:999px;padding:.22rem .6rem;cursor:pointer}
.state-nav button[aria-pressed=true]{background:var(--acc);color:var(--acc-ink);border-color:var(--acc)}
.guided{max-width:820px;margin:0 auto;padding:1.2rem}
.step{color:var(--muted);font-size:.75rem;text-transform:uppercase;letter-spacing:.1em}
.card{background:var(--paper);border:1px solid var(--line);border-radius:var(--radius);padding:1.1rem 1.2rem;box-shadow:0 2px 8px rgb(34 40 44 / 5%)}
.card h2{font-size:1.3rem;margin:.15rem 0 .3rem}.card .lead{color:var(--muted);margin:.1rem 0 .9rem}
.rows{display:flex;flex-direction:column;gap:.5rem}
.row{border:1px solid var(--line);border-radius:10px;padding:.55rem .7rem;display:grid;grid-template-columns:1fr auto;gap:.2rem .6rem;background:var(--bg)}
.row strong{font-size:.95rem}.row .meta{color:var(--muted);font-size:.82rem}.row .tag{grid-row:1/3;align-self:center;font-size:.72rem;font-weight:700;border-radius:999px;padding:.1rem .5rem;border:1px solid var(--line);white-space:nowrap}
.tag.ok{color:var(--ok);background:var(--ok-bg)}.tag.warn{color:var(--warn);background:var(--warn-bg)}.tag.danger{color:var(--danger);background:var(--danger-bg)}.tag.info{color:var(--acc)}
.note{border-radius:10px;padding:.55rem .75rem;font-size:.85rem;background:#e9f4f2;border:1px solid #bfe0db;margin-top:.8rem}
.note.warn{background:var(--warn-bg);border-color:#eed89a}.note.danger{background:var(--danger-bg);border-color:#f2bcb4}
.actions{display:flex;gap:.5rem;flex-wrap:wrap;margin-top:1rem}
button.primary,button.secondary{font:inherit;border-radius:999px;padding:.4rem .9rem;cursor:pointer}
button.primary{background:var(--acc);color:var(--acc-ink);border:1px solid var(--acc)}button.secondary{background:transparent;color:var(--ink);border:1px solid var(--line)}
.footnote{color:var(--muted);font-size:.8rem;margin-top:.8rem}
@media(max-width:640px){.guided{padding:.7rem}}
"""

D3_CSS = """
:root{--bg:#111014;--panel:#19171f;--panel2:#221f2a;--ink:#f2eef8;--muted:#a89fb8;--line:#322d3d;--acc:#ff7a59;--acc2:#b48cff;--ok:#7ee2a8;--warn:#ffc857;--danger:#ff8a8a;--radius:12px}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:15px/1.5 "Cantarell",system-ui,sans-serif}
.proto-head{display:flex;gap:1rem;justify-content:space-between;align-items:baseline;padding:.8rem 1.1rem;border-bottom:1px solid var(--line);background:var(--panel)}
.proto-head h1{font-size:1rem;margin:0;letter-spacing:.02em}.proto-head .sub{color:var(--muted);font-weight:400}
.state-nav{display:flex;flex-wrap:wrap;gap:.3rem;padding:.55rem 1.1rem;border-bottom:1px solid var(--line);background:var(--panel)}
.state-nav button{font:inherit;font-size:.72rem;border:1px solid var(--line);background:transparent;color:var(--ink);border-radius:6px;padding:.2rem .5rem;cursor:pointer}
.state-nav button[aria-pressed=true]{background:var(--acc);color:#1a0d08;border-color:var(--acc);font-weight:700}
.studio{display:grid;grid-template-columns:190px minmax(0,1fr) 260px;gap:.7rem;padding:.7rem;align-items:start}
.panel{background:var(--panel);border:1px solid var(--line);border-radius:var(--radius);padding:.7rem;min-width:0}
.panel h2{font-size:.72rem;margin:0 0 .45rem;text-transform:uppercase;letter-spacing:.12em;color:var(--muted)}
.rail ul{list-style:none;margin:0;padding:0;font-size:.82rem}.rail li{padding:.18rem 0}.rail .sel{color:var(--acc);font-weight:700}
.studio-main h3{font-size:1.25rem;margin:0 0 .2rem;letter-spacing:-.01em}.studio-main .lead{color:var(--muted);font-size:.86rem;margin:.1rem 0 .7rem}
.tiles{display:grid;grid-template-columns:repeat(auto-fill,minmax(190px,1fr));gap:.5rem}
.tile{background:var(--panel2);border:1px solid var(--line);border-radius:10px;padding:.55rem .65rem;min-width:0}
.tile .k{font-size:.68rem;text-transform:uppercase;letter-spacing:.08em;color:var(--muted)}
.tile .v{font-size:.9rem;font-weight:700;overflow-wrap:anywhere}.tile .d{font-size:.76rem;color:var(--muted)}
.note{border-left:3px solid var(--acc2);background:var(--panel2);padding:.4rem .6rem;border-radius:4px;font-size:.8rem;margin-top:.6rem}
.note.warn{border-color:var(--warn)}.note.danger{border-color:var(--danger)}.note.ok{border-color:var(--ok)}
.badge{display:inline-block;font-size:.68rem;font-weight:700;padding:.02rem .4rem;border-radius:999px;border:1px solid var(--line)}
.badge.ok{color:var(--ok)}.badge.warn{color:var(--warn)}.badge.danger{color:var(--danger)}.badge.info{color:var(--acc2)}
.actions{display:flex;gap:.45rem;flex-wrap:wrap;margin-top:.7rem}
button.primary,button.secondary{font:inherit;font-size:.8rem;border-radius:8px;padding:.3rem .65rem;cursor:pointer}
button.primary{background:var(--acc);color:#1a0d08;border:1px solid var(--acc);font-weight:700}button.secondary{background:transparent;color:var(--ink);border:1px solid var(--line)}
.timeline ol{margin:0;padding-left:1rem;font-size:.78rem;color:var(--muted)}.timeline li{margin:.3rem 0}.timeline .now{color:var(--ink);font-weight:700}
@media(max-width:900px){.studio{grid-template-columns:1fr}}
"""


def badge(text: str, tone: str = "info") -> str:
    return f'<span class="badge {tone}">{escape(text)}</span>'


def tone_of(value: str) -> str:
    v = value.lower()
    if any(w in v for w in ("conflito", "falhou", "inválido", "rejeitado", "bloqueado", "indisponível", "erro")):
        return "danger" if "conflito" not in v else "warn"
    if any(w in v for w in ("pronto", "concluída", "válida", "intacta", "selecionado", "disponível")):
        return "ok"
    if any(w in v for w in ("ambíguo", "revisão", "atenção", "requer")):
        return "warn"
    return "info"


def d1(state) -> str:
    sid, title, lead, rows, note, action = state
    table = ""
    if rows:
        body = "".join(
            f"<tr><td>{escape(a)}</td><td class='mono'>{escape(b)}</td><td>{badge(c, tone_of(c)) if c else ''}</td></tr>"
            for a, b, c in rows
        )
        table = f"<table class='tbl'><caption>{escape(title)} · dados fictícios</caption><thead><tr><th>Item</th><th>Destino/valor</th><th>Estado</th></tr></thead><tbody>{body}</tbody></table>"
    return f"""
<div class="app">
  <nav class="panel tree" aria-label="Pastas">
    <h2>Raízes</h2>
    <ul class="tree"><li class="sel">Downloads</li><li>Documentos<ul><li>Financeiro</li><li>Jurídico</li></ul></li><li>Projetos</li><li>Fotos</li></ul>
    <h2 style="margin-top:.8rem">Filtros</h2>
    <div class="mono">prontos · conflitos · inválidos</div>
  </nav>
  <main class="panel content" id="main-{sid}">
    <h3>{escape(title)}</h3>
    <p class="lead">{escape(lead)}</p>
    {table}
    <div class="note {'danger' if 'bloque' in title.lower() else ''}">{escape(note)}</div>
    <div class="actions"><button class="primary" type="button" onclick="this.textContent='(protótipo) ação registrada'">{escape(action)}</button><button class="secondary" type="button">Voltar</button></div>
  </main>
  <aside class="panel inspector" aria-label="Inspetor">
    <h2>Inspetor</h2>
    <dl><dt>Estado</dt><dd>{escape(title)}</dd><dt>Modo</dt><dd>protótipo descartável</dd><dt>Execução real</dt><dd>nenhuma</dd><dt>Dados</dt><dd>fictícios</dd></dl>
    <h2 style="margin-top:.7rem">Atalhos</h2>
    <div class="mono"><span class="kbd">J</span>/<span class="kbd">K</span> navegar · <span class="kbd">Espaço</span> marcar · <span class="kbd">Esc</span> fechar</div>
  </aside>
</div>"""


def d2(state) -> str:
    sid, title, lead, rows, note, action = state
    rows_html = "".join(
        f'<div class="row"><strong>{escape(a)}</strong><span class="tag {tone_of(c)}">{escape(c) or "info"}</span><span class="meta">{escape(b)}</span></div>'
        for a, b, c in rows
    )
    return f"""
<div class="guided">
  <p class="step">Passo · {escape(title)}</p>
  <div class="card" id="main-{sid}">
    <h2>{escape(title)}</h2>
    <p class="lead">{escape(lead)}</p>
    <div class="rows">{rows_html or '<p class="footnote">Nada para mostrar ainda.</p>'}</div>
    <div class="note">{escape(note)}</div>
    <div class="actions"><button class="primary" type="button" onclick="this.textContent='(protótipo) ação registrada'">{escape(action)}</button><button class="secondary" type="button">Agora não</button></div>
    <p class="footnote">Você pode voltar a qualquer momento. Nada é executado neste protótipo.</p>
  </div>
</div>"""


def d3(state) -> str:
    sid, title, lead, rows, note, action = state
    tiles = "".join(
        f'<div class="tile"><div class="k">{escape(a)}</div><div class="v">{escape(b)}</div><div class="d">{escape(c)}</div></div>'
        for a, b, c in rows
    )
    return f"""
<div class="studio">
  <nav class="panel rail" aria-label="Navegação">
    <h2>Biblioteca</h2>
    <ul><li class="sel">Downloads</li><li>Documentos</li><li>Projetos</li><li>Fotos</li><li>Mídia</li></ul>
    <h2 style="margin-top:.8rem">Camadas</h2>
    <ul><li>Regras</li><li>Conflitos</li><li>Histórico</li></ul>
  </nav>
  <main class="panel studio-main" id="main-{sid}">
    <h3>{escape(title)}</h3>
    <p class="lead">{escape(lead)}</p>
    <div class="tiles">{tiles or '<div class="tile"><div class="k">vazio</div><div class="v">Nada aqui</div></div>'}</div>
    <div class="note {'danger' if 'bloque' in title.lower() else ''}">{escape(note)}</div>
    <div class="actions"><button class="primary" type="button" onclick="this.textContent='(protótipo) ação registrada'">{escape(action)}</button><button class="secondary" type="button">Explorar</button></div>
  </main>
  <aside class="panel timeline" aria-label="Linha do tempo">
    <h2>Trilha</h2>
    <ol><li>Raízes autorizadas</li><li>Inventário</li><li class="now">Prévia</li><li>Revisão</li><li>Execução · bloqueada no MVP</li><li>Recuperação</li></ol>
    <h2 style="margin-top:.8rem">Estado</h2>
    <div class="mono">protótipo · nenhuma execução real</div>
  </aside>
</div>"""


def shell(title: str, css: str, nav: str, body: str) -> str:
    return f"""<!doctype html>
<html lang="pt-BR">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escape(title)}</title><style>{css}</style></head>
<body>
<header class="proto-head"><h1>FilePilot <span class="sub">· {escape(title)}</span></h1><p style="margin:0;font-size:.78rem;color:var(--muted)">Dados fictícios · nenhuma execução real · não homologado</p></header>
<nav class="state-nav" aria-label="Estados do protótipo">{nav}</nav>
<p id="state-status" role="status" style="padding:.3rem 1rem;color:var(--muted);font-size:.78rem;margin:0">Estado 1.</p>
<main>{body}</main>
<script>
const buttons=[...document.querySelectorAll('.state-nav button')];
const sections=[...document.querySelectorAll('[data-panel]')];
function show(id){{
  for(const s of sections) s.hidden = s.dataset.panel !== id;
  for(const b of buttons) b.setAttribute('aria-pressed', String(b.dataset.state===id));
  const label=buttons.find(b=>b.dataset.state===id)?.textContent ?? id;
  document.getElementById('state-status').textContent='Exibindo: '+label+'.';
}}
for(const b of buttons) b.addEventListener('click',()=>show(b.dataset.state));
show(buttons[0].dataset.state);
</script>
</body></html>
"""


def build(name: str, title: str, css: str, render) -> None:
    nav = "".join(
        f'<button type="button" data-state="{escape(s[0])}">{i + 1} · {escape(s[1])}</button>'
        for i, s in enumerate(STATES)
    )
    body = "".join(
        f'<div data-panel="{escape(s[0])}" {"hidden" if i else ""}>{render(s)}</div>'
        for i, s in enumerate(STATES)
    )
    (OUT / name).write_text(shell(title, css, nav, body), encoding="utf-8")


build("d1.html", "D1 · Precision Workspace", D1_CSS, d1)
build("d2.html", "D2 · Guided Organization", D2_CSS, d2)
build("d3.html", "D3 · Visual File Studio", D3_CSS, d3)

index_cards = "".join(
    f'<li><a href="{href}">{label}</a> · <span>{desc}</span></li>'
    for href, label, desc in [
        ("d1.html", "D1 · Precision Workspace", "denso, técnico, três painéis"),
        ("d2.html", "D2 · Guided Organization", "guiado, claro, passo a passo"),
        ("d3.html", "D3 · Visual File Studio", "espacial, visual, trilha lateral"),
    ]
)
(OUT / "index.html").write_text(
    f"""<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><title>FP-GOV-002 · previews</title>
<style>body{{font-family:system-ui,sans-serif;background:#f3f0e9;color:#20262b;margin:0;padding:2rem;line-height:1.6}}h1{{font-size:1.4rem}}ul{{list-style:none;padding:0}}li{{background:#fffdf8;border:1px solid #d7d0c4;border-radius:10px;padding:.8rem 1rem;margin:.5rem 0}}a{{color:#0f6f66;font-weight:700}}span{{color:#5c6a72}}</style></head>
<body><h1>FP-GOV-002 · três direções visuais</h1>
<p>Protótipos descartáveis, 18 estados cada, dados fictícios. Nenhuma execução real.</p>
<ul>{index_cards}</ul>
<p><a href="../../screenshots/">Screenshots</a> · <a href="../../../../../">Voltar</a></p>
</body></html>""",
    encoding="utf-8",
)

summary = {
    "directions": 3,
    "states_per_direction": len(STATES),
    "total_panels": 3 * len(STATES),
    "output": str(OUT),
}
import json

(OUT / "generation-summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
print(json.dumps(summary, indent=2))
